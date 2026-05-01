use super::{Edge, EdgeKind, FileNode, GraphStore, NodeRef, SymbolNode};
use async_trait::async_trait;
use parking_lot::Mutex;
use rusqlite::{params, Connection, OptionalExtension};
use std::sync::Arc;

pub struct SqliteGraphStore {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteGraphStore {
    pub fn new(path: impl AsRef<std::path::Path>) -> anyhow::Result<Self> {
        let conn = Connection::open(path)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    fn node_to_cols(n: &NodeRef) -> (String, String, i64) {
        match n {
            NodeRef::File { path } => (path.clone(), "".to_string(), 0),
            NodeRef::Symbol {
                file, name, line, ..
            } => (file.clone(), name.clone(), *line),
        }
    }

    fn cols_to_node(file: &str, name: &str, line: i64, kind: Option<&str>) -> NodeRef {
        if name.is_empty() && line == 0 {
            NodeRef::File {
                path: file.to_string(),
            }
        } else {
            NodeRef::Symbol {
                file: file.to_string(),
                name: name.to_string(),
                line,
                kind: kind.unwrap_or("unknown").to_string(),
            }
        }
    }
}

#[async_trait]
impl GraphStore for SqliteGraphStore {
    async fn init(&self) -> anyhow::Result<()> {
        let conn = self.conn.clone();
        tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
            let conn = conn.lock();
            conn.execute(
                r#"
                CREATE TABLE IF NOT EXISTS graph_meta(
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL,
                    updated_ms INTEGER NOT NULL
                )
                "#,
                [],
            )?;

            conn.execute(
                r#"
                CREATE TABLE IF NOT EXISTS graph_files(
                    path TEXT PRIMARY KEY,
                    lang TEXT NOT NULL,
                    cache_key TEXT NOT NULL,
                    modified_ms INTEGER NOT NULL
                )
                "#,
                [],
            )?;

            conn.execute(
                r#"
                CREATE TABLE IF NOT EXISTS graph_symbols(
                    file_path TEXT NOT NULL,
                    name TEXT NOT NULL,
                    kind TEXT NOT NULL,
                    line INTEGER NOT NULL,
                    end_line INTEGER NOT NULL,
                    signature TEXT,
                    PRIMARY KEY(file_path, name, line)
                )
                "#,
                [],
            )?;
            conn.execute(
                r#"CREATE INDEX IF NOT EXISTS graph_symbols_name_idx ON graph_symbols(name)"#,
                [],
            )?;
            conn.execute(
                r#"CREATE INDEX IF NOT EXISTS graph_symbols_file_idx ON graph_symbols(file_path)"#,
                [],
            )?;

            conn.execute(
                r#"
                CREATE TABLE IF NOT EXISTS graph_edges(
                    src_file TEXT NOT NULL,
                    src_name TEXT NOT NULL,
                    src_line INTEGER NOT NULL,
                    kind TEXT NOT NULL,
                    dst_file TEXT NOT NULL,
                    dst_name TEXT NOT NULL,
                    dst_line INTEGER NOT NULL,
                    PRIMARY KEY(src_file, src_name, src_line, kind, dst_file, dst_name, dst_line)
                )
                "#,
                [],
            )?;
            conn.execute(
                r#"CREATE INDEX IF NOT EXISTS graph_edges_src_idx ON graph_edges(src_file, src_name, src_line)"#,
                [],
            )?;
            conn.execute(
                r#"CREATE INDEX IF NOT EXISTS graph_edges_dst_idx ON graph_edges(dst_file, dst_name, dst_line)"#,
                [],
            )?;
            Ok(())
        })
        .await??;
        Ok(())
    }

    async fn set_meta(&self, key: &str, value: &str) -> anyhow::Result<()> {
        let conn = self.conn.clone();
        let key = key.to_string();
        let value = value.to_string();
        let updated_ms = chrono::Utc::now().timestamp_millis();
        tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
            let conn = conn.lock();
            conn.execute(
                r#"
                INSERT INTO graph_meta(key,value,updated_ms) VALUES(?1,?2,?3)
                ON CONFLICT(key) DO UPDATE SET value=excluded.value, updated_ms=excluded.updated_ms
                "#,
                params![key, value, updated_ms],
            )?;
            Ok(())
        })
        .await??;
        Ok(())
    }

    async fn get_meta(&self, key: &str) -> anyhow::Result<Option<String>> {
        let conn = self.conn.clone();
        let key = key.to_string();
        let out = tokio::task::spawn_blocking(move || -> anyhow::Result<Option<String>> {
            let conn = conn.lock();
            conn.query_row(
                "SELECT value FROM graph_meta WHERE key=?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(Into::into)
        })
        .await??;
        Ok(out)
    }

    async fn upsert_file(&self, node: FileNode) -> anyhow::Result<()> {
        let conn = self.conn.clone();
        tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
            let conn = conn.lock();
            conn.execute(
                r#"
                INSERT INTO graph_files(path, lang, cache_key, modified_ms)
                VALUES (?1, ?2, ?3, ?4)
                ON CONFLICT(path) DO UPDATE SET
                    lang=excluded.lang,
                    cache_key=excluded.cache_key,
                    modified_ms=excluded.modified_ms
                "#,
                params![node.path, node.lang, node.cache_key, node.modified_ms],
            )?;
            Ok(())
        })
        .await??;
        Ok(())
    }

    async fn get_file_cache_key(&self, file_path: &str) -> anyhow::Result<Option<String>> {
        let conn = self.conn.clone();
        let file_path = file_path.to_string();
        let out = tokio::task::spawn_blocking(move || -> anyhow::Result<Option<String>> {
            let conn = conn.lock();
            let mut stmt = conn.prepare("SELECT cache_key FROM graph_files WHERE path=?1")?;
            let val: Option<String> = stmt
                .query_row(params![file_path], |r| r.get(0))
                .optional()?;
            Ok(val)
        })
        .await??;
        Ok(out)
    }

    async fn replace_symbols(
        &self,
        file_path: &str,
        symbols: Vec<SymbolNode>,
    ) -> anyhow::Result<()> {
        let conn = self.conn.clone();
        let file_path = file_path.to_string();
        tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
            let mut conn = conn.lock();
            let tx = conn.transaction()?;
            tx.execute("DELETE FROM graph_symbols WHERE file_path=?1", params![file_path])?;
            {
                let mut stmt = tx.prepare(
                    "INSERT INTO graph_symbols(file_path, name, kind, line, end_line, signature) VALUES (?1,?2,?3,?4,?5,?6)",
                )?;
                for s in symbols {
                    stmt.execute(params![
                        s.file_path,
                        s.name,
                        s.kind,
                        s.line,
                        s.end_line,
                        s.signature
                    ])?;
                }
            }
            tx.commit()?;
            Ok(())
        })
        .await??;
        Ok(())
    }

    async fn replace_edges(&self, src_file_path: &str, edges: Vec<Edge>) -> anyhow::Result<()> {
        let conn = self.conn.clone();
        let src_file_path = src_file_path.to_string();
        tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
            let mut conn = conn.lock();
            let tx = conn.transaction()?;
            tx.execute(
                "DELETE FROM graph_edges WHERE src_file=?1",
                params![src_file_path],
            )?;
            {
                let mut stmt = tx.prepare(
                    "INSERT OR IGNORE INTO graph_edges(src_file,src_name,src_line,kind,dst_file,dst_name,dst_line) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                )?;
                for e in edges {
                    let (sf, sn, sl) = Self::node_to_cols(&e.src);
                    let (df, dn, dl) = Self::node_to_cols(&e.dst);
                    stmt.execute(params![sf, sn, sl, e.kind.as_str(), df, dn, dl])?;
                }
            }
            tx.commit()?;
            Ok(())
        })
        .await??;
        Ok(())
    }

    async fn query_symbols_by_name(
        &self,
        name: &str,
        limit: usize,
    ) -> anyhow::Result<Vec<SymbolNode>> {
        let conn = self.conn.clone();
        let name = name.to_string();
        let limit = limit.clamp(1, 200) as i64;
        let out = tokio::task::spawn_blocking(move || -> anyhow::Result<Vec<SymbolNode>> {
            let conn = conn.lock();
            let mut out = Vec::new();
            let mut stmt_exact = conn.prepare(
                "SELECT file_path,name,kind,line,end_line,signature FROM graph_symbols WHERE name=?1 ORDER BY file_path,line LIMIT ?2",
            )?;
            let mut rows = stmt_exact.query(params![name, limit])?;
            while let Some(r) = rows.next()? {
                out.push(SymbolNode {
                    file_path: r.get(0)?,
                    name: r.get(1)?,
                    kind: r.get(2)?,
                    line: r.get(3)?,
                    end_line: r.get(4)?,
                    signature: r.get(5)?,
                });
            }
            if !out.is_empty() {
                return Ok(out);
            }

            // Deterministic fallback: substring match for natural-language queries.
            // This intentionally stays simple (no FTS) and bounded by `limit`.
            let pattern = format!("%{}%", name);
            let mut stmt_like = conn.prepare(
                "SELECT file_path,name,kind,line,end_line,signature FROM graph_symbols WHERE name LIKE ?1 ORDER BY file_path,line LIMIT ?2",
            )?;
            let mut rows = stmt_like.query(params![pattern, limit])?;
            while let Some(r) = rows.next()? {
                out.push(SymbolNode {
                    file_path: r.get(0)?,
                    name: r.get(1)?,
                    kind: r.get(2)?,
                    line: r.get(3)?,
                    end_line: r.get(4)?,
                    signature: r.get(5)?,
                });
            }
            Ok(out)
        })
        .await??;
        Ok(out)
    }

    async fn get_file_symbols(&self, file_path: &str) -> anyhow::Result<Vec<SymbolNode>> {
        let conn = self.conn.clone();
        let file_path = file_path.to_string();
        let out = tokio::task::spawn_blocking(move || -> anyhow::Result<Vec<SymbolNode>> {
            let conn = conn.lock();
            let mut stmt = conn.prepare(
                "SELECT file_path,name,kind,line,end_line,signature FROM graph_symbols WHERE file_path=?1 ORDER BY line",
            )?;
            let mut rows = stmt.query(params![file_path])?;
            let mut out = Vec::new();
            while let Some(r) = rows.next()? {
                out.push(SymbolNode {
                    file_path: r.get(0)?,
                    name: r.get(1)?,
                    kind: r.get(2)?,
                    line: r.get(3)?,
                    end_line: r.get(4)?,
                    signature: r.get(5)?,
                });
            }
            Ok(out)
        })
        .await??;
        Ok(out)
    }

    async fn neighbors(
        &self,
        node: &NodeRef,
        limit: usize,
    ) -> anyhow::Result<Vec<(EdgeKind, NodeRef)>> {
        let conn = self.conn.clone();
        let (f, n, l) = Self::node_to_cols(node);
        let limit = limit.clamp(1, 500) as i64;
        let out = tokio::task::spawn_blocking(move || -> anyhow::Result<Vec<(EdgeKind, NodeRef)>> {
            let conn = conn.lock();
            let mut out: Vec<(EdgeKind, NodeRef)> = Vec::new();
            let mut stmt_kind = conn.prepare(
                "SELECT kind FROM graph_symbols WHERE file_path=?1 AND name=?2 AND line=?3",
            )?;

            // Outgoing edges
            let mut stmt = conn.prepare(
                "SELECT kind,dst_file,dst_name,dst_line FROM graph_edges WHERE src_file=?1 AND src_name=?2 AND src_line=?3 ORDER BY kind,dst_file,dst_name,dst_line LIMIT ?4",
            )?;
            let mut rows = stmt.query(params![f, n, l, limit])?;
            while let Some(r) = rows.next()? {
                let kind_s: String = r.get(0)?;
                let Some(kind) = EdgeKind::from_str(&kind_s) else { continue };
                let df: String = r.get(1)?;
                let dn: String = r.get(2)?;
                let dl: i64 = r.get(3)?;
                let sym_kind: Option<String> = if dn.is_empty() && dl == 0 {
                    None
                } else {
                    stmt_kind
                        .query_row(params![df, dn, dl], |row| row.get(0))
                        .optional()?
                };
                let node = match sym_kind.as_deref() {
                    Some(k) => Self::cols_to_node(&df, &dn, dl, Some(k)),
                    None => Self::cols_to_node(&df, &dn, dl, None),
                };
                out.push((kind, node));
            }

            // Incoming edges (treat as undirected neighbor for impact)
            let mut stmt_in = conn.prepare(
                "SELECT kind,src_file,src_name,src_line FROM graph_edges WHERE dst_file=?1 AND dst_name=?2 AND dst_line=?3 ORDER BY kind,src_file,src_name,src_line LIMIT ?4",
            )?;
            let mut rows = stmt_in.query(params![f, n, l, limit])?;
            while let Some(r) = rows.next()? {
                let kind_s: String = r.get(0)?;
                let Some(kind) = EdgeKind::from_str(&kind_s) else { continue };
                let sf: String = r.get(1)?;
                let sn: String = r.get(2)?;
                let sl: i64 = r.get(3)?;
                let sym_kind: Option<String> = if sn.is_empty() && sl == 0 {
                    None
                } else {
                    stmt_kind
                        .query_row(params![sf, sn, sl], |row| row.get(0))
                        .optional()?
                };
                let node = match sym_kind.as_deref() {
                    Some(k) => Self::cols_to_node(&sf, &sn, sl, Some(k)),
                    None => Self::cols_to_node(&sf, &sn, sl, None),
                };
                out.push((kind, node));
            }

            Ok(out)
        })
        .await??;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sqlite_graphstore_roundtrip_and_impact() {
        let tmp = std::env::temp_dir().join(format!("omen_graph_{}.db", uuid::Uuid::new_v4()));
        let store = SqliteGraphStore::new(&tmp).unwrap();
        store.init().await.unwrap();

        store
            .upsert_file(FileNode {
                path: "src/lib.rs".to_string(),
                lang: "rust".to_string(),
                cache_key: "abc".to_string(),
                modified_ms: 1,
            })
            .await
            .unwrap();

        store
            .replace_symbols(
                "src/lib.rs",
                vec![
                    SymbolNode {
                        file_path: "src/lib.rs".to_string(),
                        name: "a".to_string(),
                        kind: "fn".to_string(),
                        line: 1,
                        end_line: 1,
                        signature: None,
                    },
                    SymbolNode {
                        file_path: "src/lib.rs".to_string(),
                        name: "b".to_string(),
                        kind: "fn".to_string(),
                        line: 2,
                        end_line: 2,
                        signature: None,
                    },
                ],
            )
            .await
            .unwrap();

        store
            .replace_edges(
                "src/lib.rs",
                vec![Edge {
                    src: NodeRef::Symbol {
                        file: "src/lib.rs".to_string(),
                        name: "a".to_string(),
                        line: 1,
                        kind: "fn".to_string(),
                    },
                    kind: EdgeKind::Ref,
                    dst: NodeRef::Symbol {
                        file: "src/lib.rs".to_string(),
                        name: "b".to_string(),
                        line: 2,
                        kind: "fn".to_string(),
                    },
                }],
            )
            .await
            .unwrap();

        let impact = store
            .impact_expand(
                vec![NodeRef::Symbol {
                    file: "src/lib.rs".to_string(),
                    name: "a".to_string(),
                    line: 1,
                    kind: "fn".to_string(),
                }],
                2,
                50,
                200,
            )
            .await
            .unwrap();

        assert!(impact
            .iter()
            .any(|n| matches!(&n.node, NodeRef::Symbol { name, .. } if name == "b")));
    }

    #[tokio::test]
    async fn sqlite_graphstore_meta_roundtrip() {
        let tmp = std::env::temp_dir().join(format!("omen_graph_meta_{}.db", uuid::Uuid::new_v4()));
        let store = SqliteGraphStore::new(&tmp).unwrap();
        store.init().await.unwrap();

        store
            .set_meta("graph_index.omen_version", "0.1.0-test")
            .await
            .unwrap();
        assert_eq!(
            store.get_meta("graph_index.omen_version").await.unwrap(),
            Some("0.1.0-test".to_string())
        );
    }
}
