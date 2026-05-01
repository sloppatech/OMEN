use anyhow::Result;
use rusqlite::{params, Connection, OpenFlags};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryTier {
    Working,
    Episodic,
    Factual,
}

impl MemoryTier {
    pub fn as_str(self) -> &'static str {
        match self {
            MemoryTier::Working => "working",
            MemoryTier::Episodic => "episodic",
            MemoryTier::Factual => "factual",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "working" => Some(MemoryTier::Working),
            "episodic" => Some(MemoryTier::Episodic),
            "factual" => Some(MemoryTier::Factual),
            _ => None,
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryScope {
    Global,
    Project,
}

impl MemoryScope {
    #[allow(dead_code)]
    pub fn as_str(self) -> &'static str {
        match self {
            MemoryScope::Global => "global",
            MemoryScope::Project => "project",
        }
    }
}

#[derive(Debug, Clone)]
pub struct MemoryItem {
    pub id: String,
    pub tier: MemoryTier,
    pub content: String,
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
        CREATE TABLE IF NOT EXISTS memory_items (
            id TEXT PRIMARY KEY,
            tier TEXT NOT NULL,
            content TEXT NOT NULL,
            tags TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS memory_items_tier ON memory_items(tier);
        "#,
    )?;

    // Best-effort: FTS5.
    let _ = conn.execute_batch(
        r#"
        CREATE VIRTUAL TABLE IF NOT EXISTS memory_fts USING fts5(
            id,
            tier,
            tags,
            content
        );
        "#,
    );

    Ok(())
}

pub fn open_db(path: &Path) -> Result<Connection> {
    let conn = open_sqlite(path)?;
    ensure_schema(&conn)?;
    Ok(conn)
}

pub fn add_item(
    conn: &Connection,
    tier: MemoryTier,
    content: &str,
    tags: &[String],
) -> Result<String> {
    ensure_schema(conn)?;
    let id = uuid::Uuid::new_v4().to_string();
    let created_at = chrono::Utc::now().to_rfc3339();
    let tags_json = serde_json::to_string(tags).unwrap_or_else(|_| "[]".to_string());

    conn.execute(
        r#"
        INSERT INTO memory_items(id, tier, content, tags, created_at)
        VALUES (?1, ?2, ?3, ?4, ?5);
        "#,
        params![id, tier.as_str(), content, tags_json, created_at],
    )?;

    // Best-effort mirror into FTS.
    let _ = conn.execute(
        r#"INSERT INTO memory_fts(id, tier, tags, content) VALUES (?1, ?2, ?3, ?4);"#,
        params![id, tier.as_str(), tags.join(", "), content],
    );

    Ok(id)
}

pub fn promote_tier(conn: &Connection, from: MemoryTier, to: MemoryTier) -> Result<usize> {
    ensure_schema(conn)?;
    let changed = conn.execute(
        "UPDATE memory_items SET tier=?1 WHERE tier=?2",
        params![to.as_str(), from.as_str()],
    )?;
    Ok(changed)
}

pub fn search_text(
    conn: &Connection,
    query: &str,
    tiers: &[MemoryTier],
    limit: usize,
) -> Result<Vec<MemoryItem>> {
    ensure_schema(conn)?;
    let limit = limit.clamp(1, 50) as i64;
    let tier_list: Vec<String> = tiers.iter().map(|t| t.as_str().to_string()).collect();

    // LIKE fallback (and also used when tier list is small).
    let like = format!("%{}%", query);
    let placeholders = (0..tier_list.len())
        .map(|_| "?")
        .collect::<Vec<_>>()
        .join(",");
    let sql = format!(
        r#"
        SELECT id, tier, content
        FROM memory_items
        WHERE (content LIKE ? OR tags LIKE ?)
        AND tier IN ({})
        ORDER BY created_at DESC
        LIMIT ?;
        "#,
        placeholders
    );

    let mut stmt = conn.prepare(&sql)?;
    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
    params_vec.push(Box::new(like.clone()));
    params_vec.push(Box::new(like));
    for t in &tier_list {
        params_vec.push(Box::new(t.clone()));
    }
    params_vec.push(Box::new(limit));

    let mut rows = stmt.query(rusqlite::params_from_iter(params_vec.iter().map(|b| &**b)))?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        let tier_str: String = row.get(1)?;
        let tier = MemoryTier::parse(&tier_str).unwrap_or(MemoryTier::Episodic);
        out.push(MemoryItem {
            id: row.get(0)?,
            tier,
            content: row.get(2)?,
        });
    }
    Ok(out)
}
