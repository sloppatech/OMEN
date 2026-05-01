use anyhow::Result;
use rusqlite::{params, Connection, OpenFlags};
use std::path::Path;

pub mod ingest_directory;

#[derive(Debug, Clone)]
pub struct DocHit {
    pub scope: DocScope,
    pub krate: String,
    pub path: String,
    pub signature: Option<String>,
    pub snippet: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocScope {
    Global,
    Project,
}

fn open_sqlite(path: &Path) -> Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
        | OpenFlags::SQLITE_OPEN_CREATE
        | OpenFlags::SQLITE_OPEN_FULL_MUTEX;
    Ok(Connection::open_with_flags(path, flags)?)
}

fn ensure_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS docs_items (
            id INTEGER PRIMARY KEY,
            crate TEXT NOT NULL,
            path TEXT NOT NULL,
            signature TEXT,
            docs TEXT,
            url TEXT,
            updated_at TEXT NOT NULL
        );

        CREATE UNIQUE INDEX IF NOT EXISTS docs_items_unique
            ON docs_items(crate, path);
        "#,
    )?;

    // Migration: add rust_version column to existing DBs.
    // SQLite doesn't support IF NOT EXISTS on ADD COLUMN; ignore the duplicate-column error.
    let _ = conn.execute_batch("ALTER TABLE docs_items ADD COLUMN rust_version TEXT;");

    // Best-effort: FTS5. If unavailable, searches will fall back to LIKE.
    let _ = conn.execute_batch(
        r#"
        CREATE VIRTUAL TABLE IF NOT EXISTS docs_fts USING fts5(
            crate,
            path,
            signature,
            docs
        );
        "#,
    );

    Ok(())
}

pub fn upsert_doc_item(
    conn: &Connection,
    krate: &str,
    path: &str,
    signature: Option<&str>,
    docs: Option<&str>,
    url: Option<&str>,
    rust_version: Option<&str>,
) -> Result<()> {
    ensure_schema(conn)?;

    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        r#"
        INSERT INTO docs_items(crate, path, signature, docs, url, updated_at, rust_version)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        ON CONFLICT(crate, path) DO UPDATE SET
            signature=excluded.signature,
            docs=excluded.docs,
            url=excluded.url,
            updated_at=excluded.updated_at,
            rust_version=excluded.rust_version;
        "#,
        params![krate, path, signature, docs, url, now, rust_version],
    )?;

    // Best-effort mirror into FTS table.
    let _ = conn.execute(
        r#"
        INSERT INTO docs_fts(crate, path, signature, docs)
        VALUES (?1, ?2, ?3, ?4);
        "#,
        params![krate, path, signature, docs],
    );

    Ok(())
}

fn has_fts(conn: &Connection) -> bool {
    conn.prepare("SELECT 1 FROM sqlite_master WHERE type='table' AND name='docs_fts'")
        .and_then(|mut s| s.exists([]))
        .unwrap_or(false)
}

pub fn search(
    conn: &Connection,
    scope: DocScope,
    query: &str,
    max_results: usize,
    crate_filter: Option<&str>,
) -> Result<Vec<DocHit>> {
    ensure_schema(conn)?;
    let max_results = max_results.clamp(1, 50);

    if has_fts(conn) {
        if let Some(krate) = crate_filter {
            let mut stmt = conn.prepare(
                r#"
                SELECT crate, path, signature, substr(coalesce(docs,''), 1, 240) as snippet
                FROM docs_fts
                WHERE docs_fts MATCH ?1 AND crate = ?2
                LIMIT ?3;
                "#,
            )?;
            let rows = stmt.query_map(params![query, krate, max_results as i64], |row| {
                Ok(DocHit {
                    scope,
                    krate: row.get::<_, String>(0)?,
                    path: row.get::<_, String>(1)?,
                    signature: row.get::<_, Option<String>>(2)?,
                    snippet: row.get::<_, Option<String>>(3)?,
                })
            })?;
            return Ok(rows.filter_map(|r| r.ok()).collect());
        } else {
            let mut stmt = conn.prepare(
                r#"
                SELECT crate, path, signature, substr(coalesce(docs,''), 1, 240) as snippet
                FROM docs_fts
                WHERE docs_fts MATCH ?1
                LIMIT ?2;
                "#,
            )?;
            let rows = stmt.query_map(params![query, max_results as i64], |row| {
                Ok(DocHit {
                    scope,
                    krate: row.get::<_, String>(0)?,
                    path: row.get::<_, String>(1)?,
                    signature: row.get::<_, Option<String>>(2)?,
                    snippet: row.get::<_, Option<String>>(3)?,
                })
            })?;
            return Ok(rows.filter_map(|r| r.ok()).collect());
        }
    }

    let like = format!("%{}%", query);
    if let Some(krate) = crate_filter {
        let mut stmt = conn.prepare(
            r#"
            SELECT crate, path, signature, substr(coalesce(docs,''), 1, 240) as snippet
            FROM docs_items
            WHERE (crate LIKE ?1 OR path LIKE ?1 OR signature LIKE ?1 OR docs LIKE ?1)
              AND crate = ?2
            LIMIT ?3;
            "#,
        )?;
        let rows = stmt.query_map(params![like, krate, max_results as i64], |row| {
            Ok(DocHit {
                scope,
                krate: row.get::<_, String>(0)?,
                path: row.get::<_, String>(1)?,
                signature: row.get::<_, Option<String>>(2)?,
                snippet: row.get::<_, Option<String>>(3)?,
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    } else {
        let mut stmt = conn.prepare(
            r#"
            SELECT crate, path, signature, substr(coalesce(docs,''), 1, 240) as snippet
            FROM docs_items
            WHERE crate LIKE ?1 OR path LIKE ?1 OR signature LIKE ?1 OR docs LIKE ?1
            LIMIT ?2;
            "#,
        )?;
        let rows = stmt.query_map(params![like, max_results as i64], |row| {
            Ok(DocHit {
                scope,
                krate: row.get::<_, String>(0)?,
                path: row.get::<_, String>(1)?,
                signature: row.get::<_, Option<String>>(2)?,
                snippet: row.get::<_, Option<String>>(3)?,
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }
}

/// Returns `(crate_name, item_count, rust_version)` rows, sorted by crate name.
pub fn list_ingested(conn: &Connection) -> Result<Vec<(String, usize, Option<String>)>> {
    ensure_schema(conn)?;
    let mut stmt = conn.prepare(
        r#"
        SELECT crate, COUNT(*) as cnt, MAX(rust_version) as rv
        FROM docs_items
        GROUP BY crate
        ORDER BY crate;
        "#,
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)? as usize,
            row.get::<_, Option<String>>(2)?,
        ))
    })?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}

pub fn open_global_db(path: &Path) -> Result<Connection> {
    let conn = open_sqlite(path)?;
    ensure_schema(&conn)?;
    Ok(conn)
}

pub fn open_project_db(path: &Path) -> Result<Connection> {
    let conn = open_sqlite(path)?;
    ensure_schema(&conn)?;
    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docs_search_can_filter_by_crate() {
        let conn = Connection::open_in_memory().unwrap();
        upsert_doc_item(
            &conn,
            "module_summaries",
            "src/app_core/_module_summary.md#chunk=0",
            Some("app_core"),
            Some("Sovereign state and command execution."),
            None,
            None,
        )
        .unwrap();
        upsert_doc_item(
            &conn,
            "other_docs",
            "README.md#chunk=0",
            Some("README"),
            Some("General documentation."),
            None,
            None,
        )
        .unwrap();

        let hits = search(
            &conn,
            DocScope::Global,
            "Sovereign",
            10,
            Some("module_summaries"),
        )
        .unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].krate, "module_summaries");
    }
}
