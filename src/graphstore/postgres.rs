use super::{Edge, EdgeKind, FileNode, GraphStore, NodeRef, SymbolNode};
use async_trait::async_trait;
use tokio_postgres::Client;

pub struct PostgresGraphStore {
    client: Client,
    schema: String,
}

impl PostgresGraphStore {
    pub fn new(client: Client, schema: String) -> Self {
        Self { client, schema }
    }

    fn tbl(&self, name: &str) -> String {
        format!("\"{}\".{}", self.schema, name)
    }

    fn node_to_cols(n: &NodeRef) -> (String, String, i64) {
        match n {
            NodeRef::File { path } => (path.clone(), "".to_string(), 0),
            NodeRef::Symbol {
                file, name, line, ..
            } => (file.clone(), name.clone(), *line),
        }
    }
}

#[async_trait]
impl GraphStore for PostgresGraphStore {
    async fn init(&self) -> anyhow::Result<()> {
        let meta = self.tbl("graph_meta");
        let files = self.tbl("graph_files");
        let symbols = self.tbl("graph_symbols");
        let edges = self.tbl("graph_edges");

        self.client
            .execute(
                &format!(
                    r#"
                    CREATE TABLE IF NOT EXISTS {}(
                        key TEXT PRIMARY KEY,
                        value TEXT NOT NULL,
                        updated_ms BIGINT NOT NULL
                    )
                    "#,
                    meta
                ),
                &[],
            )
            .await?;

        self.client
            .execute(
                &format!(
                    r#"
                    CREATE TABLE IF NOT EXISTS {}(
                        path TEXT PRIMARY KEY,
                        lang TEXT NOT NULL,
                        cache_key TEXT NOT NULL,
                        modified_ms BIGINT NOT NULL
                    )
                    "#,
                    files
                ),
                &[],
            )
            .await?;

        self.client
            .execute(
                &format!(
                    r#"
                    CREATE TABLE IF NOT EXISTS {}(
                        file_path TEXT NOT NULL,
                        name TEXT NOT NULL,
                        kind TEXT NOT NULL,
                        line BIGINT NOT NULL,
                        end_line BIGINT NOT NULL,
                        signature TEXT,
                        PRIMARY KEY(file_path, name, line)
                    )
                    "#,
                    symbols
                ),
                &[],
            )
            .await?;
        let _ = self
            .client
            .execute(
                &format!(
                    r#"CREATE INDEX IF NOT EXISTS graph_symbols_name_idx ON {}(name)"#,
                    symbols
                ),
                &[],
            )
            .await;

        self.client
            .execute(
                &format!(
                    r#"
                    CREATE TABLE IF NOT EXISTS {}(
                        src_file TEXT NOT NULL,
                        src_name TEXT NOT NULL,
                        src_line BIGINT NOT NULL,
                        kind TEXT NOT NULL,
                        dst_file TEXT NOT NULL,
                        dst_name TEXT NOT NULL,
                        dst_line BIGINT NOT NULL,
                        PRIMARY KEY(src_file, src_name, src_line, kind, dst_file, dst_name, dst_line)
                    )
                    "#,
                    edges
                ),
                &[],
            )
            .await?;

        Ok(())
    }

    async fn set_meta(&self, key: &str, value: &str) -> anyhow::Result<()> {
        let meta = self.tbl("graph_meta");
        let updated_ms = chrono::Utc::now().timestamp_millis();
        self.client
            .execute(
                &format!(
                    r#"
                    INSERT INTO {}(key,value,updated_ms) VALUES($1,$2,$3)
                    ON CONFLICT(key) DO UPDATE SET value=EXCLUDED.value, updated_ms=EXCLUDED.updated_ms
                    "#,
                    meta
                ),
                &[&key, &value, &updated_ms],
            )
            .await?;
        Ok(())
    }

    async fn get_meta(&self, key: &str) -> anyhow::Result<Option<String>> {
        let meta = self.tbl("graph_meta");
        let row = self
            .client
            .query_opt(
                &format!(r#"SELECT value FROM {} WHERE key=$1"#, meta),
                &[&key],
            )
            .await?;
        Ok(row.map(|r| r.get(0)))
    }

    async fn upsert_file(&self, node: FileNode) -> anyhow::Result<()> {
        let files = self.tbl("graph_files");
        self.client
            .execute(
                &format!(
                    r#"
                    INSERT INTO {}(path, lang, cache_key, modified_ms)
                    VALUES ($1,$2,$3,$4)
                    ON CONFLICT(path) DO UPDATE SET
                        lang=EXCLUDED.lang,
                        cache_key=EXCLUDED.cache_key,
                        modified_ms=EXCLUDED.modified_ms
                    "#,
                    files
                ),
                &[&node.path, &node.lang, &node.cache_key, &node.modified_ms],
            )
            .await?;
        Ok(())
    }

    async fn get_file_cache_key(&self, file_path: &str) -> anyhow::Result<Option<String>> {
        let files = self.tbl("graph_files");
        let row = self
            .client
            .query_opt(
                &format!("SELECT cache_key FROM {} WHERE path=$1", files),
                &[&file_path],
            )
            .await?;
        Ok(row.map(|r| r.get::<_, String>(0)))
    }

    async fn replace_symbols(
        &self,
        file_path: &str,
        symbols: Vec<SymbolNode>,
    ) -> anyhow::Result<()> {
        let tbl = self.tbl("graph_symbols");
        self.client
            .execute(
                &format!("DELETE FROM {} WHERE file_path=$1", tbl),
                &[&file_path],
            )
            .await?;
        for s in symbols {
            let _ = self
                .client
                .execute(
                    &format!(
                        "INSERT INTO {}(file_path,name,kind,line,end_line,signature) VALUES ($1,$2,$3,$4,$5,$6)",
                        tbl
                    ),
                    &[&s.file_path, &s.name, &s.kind, &s.line, &s.end_line, &s.signature],
                )
                .await?;
        }
        Ok(())
    }

    async fn replace_edges(&self, src_file_path: &str, edges: Vec<Edge>) -> anyhow::Result<()> {
        let tbl = self.tbl("graph_edges");
        self.client
            .execute(
                &format!("DELETE FROM {} WHERE src_file=$1", tbl),
                &[&src_file_path],
            )
            .await?;
        for e in edges {
            let (sf, sn, sl) = Self::node_to_cols(&e.src);
            let (df, dn, dl) = Self::node_to_cols(&e.dst);
            let _ = self
                .client
                .execute(
                    &format!(
                        "INSERT INTO {}(src_file,src_name,src_line,kind,dst_file,dst_name,dst_line) VALUES ($1,$2,$3,$4,$5,$6,$7) ON CONFLICT DO NOTHING",
                        tbl
                    ),
                    &[&sf, &sn, &sl, &e.kind.as_str(), &df, &dn, &dl],
                )
                .await?;
        }
        Ok(())
    }

    async fn query_symbols_by_name(
        &self,
        name: &str,
        limit: usize,
    ) -> anyhow::Result<Vec<SymbolNode>> {
        let tbl = self.tbl("graph_symbols");
        let limit = (limit.clamp(1, 200)) as i64;
        let rows = self
            .client
            .query(
                &format!(
                    "SELECT file_path,name,kind,line,end_line,signature FROM {} WHERE name=$1 ORDER BY file_path,line LIMIT $2",
                    tbl
                ),
                &[&name, &limit],
            )
            .await?;
        if !rows.is_empty() {
            return Ok(rows
                .into_iter()
                .map(|r| SymbolNode {
                    file_path: r.get(0),
                    name: r.get(1),
                    kind: r.get(2),
                    line: r.get(3),
                    end_line: r.get(4),
                    signature: r.get(5),
                })
                .collect());
        }

        // Deterministic fallback: substring match for natural-language queries.
        let pattern = format!("%{}%", name);
        let rows = self
            .client
            .query(
                &format!(
                    "SELECT file_path,name,kind,line,end_line,signature FROM {} WHERE name LIKE $1 ORDER BY file_path,line LIMIT $2",
                    tbl
                ),
                &[&pattern, &limit],
            )
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| SymbolNode {
                file_path: r.get(0),
                name: r.get(1),
                kind: r.get(2),
                line: r.get(3),
                end_line: r.get(4),
                signature: r.get(5),
            })
            .collect())
    }

    async fn get_file_symbols(&self, file_path: &str) -> anyhow::Result<Vec<SymbolNode>> {
        let tbl = self.tbl("graph_symbols");
        let rows = self
            .client
            .query(
                &format!(
                    "SELECT file_path,name,kind,line,end_line,signature FROM {} WHERE file_path=$1 ORDER BY line",
                    tbl
                ),
                &[&file_path],
            )
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| SymbolNode {
                file_path: r.get(0),
                name: r.get(1),
                kind: r.get(2),
                line: r.get(3),
                end_line: r.get(4),
                signature: r.get(5),
            })
            .collect())
    }

    async fn neighbors(
        &self,
        node: &NodeRef,
        limit: usize,
    ) -> anyhow::Result<Vec<(EdgeKind, NodeRef)>> {
        let tbl = self.tbl("graph_edges");
        let sym_tbl = self.tbl("graph_symbols");
        let limit = (limit.clamp(1, 500)) as i64;
        let (f, n, l) = Self::node_to_cols(node);

        let mut out = Vec::new();
        let rows = self
            .client
            .query(
                &format!(
                    "SELECT e.kind,e.dst_file,e.dst_name,e.dst_line,s.kind \
                     FROM {} e \
                     LEFT JOIN {} s ON s.file_path=e.dst_file AND s.name=e.dst_name AND s.line=e.dst_line \
                     WHERE e.src_file=$1 AND e.src_name=$2 AND e.src_line=$3 \
                     ORDER BY e.kind,e.dst_file,e.dst_name,e.dst_line LIMIT $4",
                    tbl, sym_tbl
                ),
                &[&f, &n, &l, &limit],
            )
            .await
            .unwrap_or_default();
        for r in rows {
            let kind_s: String = r.get(0);
            let Some(kind) = EdgeKind::from_str(&kind_s) else {
                continue;
            };
            let df: String = r.get(1);
            let dn: String = r.get(2);
            let dl: i64 = r.get(3);
            let sk: Option<String> = r.get(4);
            let next = if dn.is_empty() && dl == 0 {
                NodeRef::File { path: df }
            } else {
                NodeRef::Symbol {
                    file: df,
                    name: dn,
                    line: dl,
                    kind: sk.unwrap_or_else(|| "unknown".to_string()),
                }
            };
            out.push((kind, next));
        }

        let rows_in = self
            .client
            .query(
                &format!(
                    "SELECT e.kind,e.src_file,e.src_name,e.src_line,s.kind \
                     FROM {} e \
                     LEFT JOIN {} s ON s.file_path=e.src_file AND s.name=e.src_name AND s.line=e.src_line \
                     WHERE e.dst_file=$1 AND e.dst_name=$2 AND e.dst_line=$3 \
                     ORDER BY e.kind,e.src_file,e.src_name,e.src_line LIMIT $4",
                    tbl, sym_tbl
                ),
                &[&f, &n, &l, &limit],
            )
            .await
            .unwrap_or_default();
        for r in rows_in {
            let kind_s: String = r.get(0);
            let Some(kind) = EdgeKind::from_str(&kind_s) else {
                continue;
            };
            let sf: String = r.get(1);
            let sn: String = r.get(2);
            let sl: i64 = r.get(3);
            let sk: Option<String> = r.get(4);
            let next = if sn.is_empty() && sl == 0 {
                NodeRef::File { path: sf }
            } else {
                NodeRef::Symbol {
                    file: sf,
                    name: sn,
                    line: sl,
                    kind: sk.unwrap_or_else(|| "unknown".to_string()),
                }
            };
            out.push((kind, next));
        }

        Ok(out)
    }
}
