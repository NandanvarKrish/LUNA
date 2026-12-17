use rusqlite::{params, Connection};
use serde::Serialize;
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("SQLite error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Integrity check failed: {0}")]
    Integrity(String),
}

const MIGRATION_001: &str = r#"
CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS conversations (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    incognito INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS messages (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    model_id TEXT,
    created_at TEXT NOT NULL,
    FOREIGN KEY (conversation_id) REFERENCES conversations(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS notes (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts USING fts5(
    note_id UNINDEXED,
    title,
    content
);

CREATE TABLE IF NOT EXISTS permission_grants (
    id TEXT PRIMARY KEY,
    capability TEXT NOT NULL,
    scope TEXT NOT NULL,
    granted_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS audit_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp_utc TEXT NOT NULL,
    trace_id TEXT NOT NULL,
    initiator TEXT NOT NULL,
    tool_id TEXT NOT NULL,
    args_summary TEXT NOT NULL,
    risk_tier TEXT NOT NULL,
    policy_decision TEXT NOT NULL,
    execution_status TEXT NOT NULL
);
"#;

const MIGRATION_002: &str = r#"
CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts USING fts5(
    message_id UNINDEXED,
    conversation_id UNINDEXED,
    role UNINDEXED,
    content
);

CREATE TABLE IF NOT EXISTS memories (
    id TEXT PRIMARY KEY,
    category TEXT NOT NULL DEFAULT 'general',
    content TEXT NOT NULL,
    source_conversation_id TEXT,
    active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE VIRTUAL TABLE IF NOT EXISTS memories_fts USING fts5(
    memory_id UNINDEXED,
    category UNINDEXED,
    content
);
"#;

#[derive(Debug, Clone, Serialize)]
pub struct ConversationRecord {
    pub id: String,
    pub title: String,
    pub incognito: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MessageRecord {
    pub id: String,
    pub conversation_id: String,
    pub role: String,
    pub content: String,
    pub model_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemoryRecord {
    pub id: String,
    pub category: String,
    pub content: String,
    pub source_conversation_id: Option<String>,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
}

pub fn init_database(db_path: &Path) -> Result<Connection, DbError> {
    if let Some(parent) = db_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let existed = db_path.exists();
    if existed {
        let check_conn = Connection::open(db_path)?;
        let check: String = check_conn.query_row("PRAGMA quick_check;", [], |r| r.get(0))?;
        if check != "ok" {
            return Err(DbError::Integrity(check));
        }
    }

    let conn = Connection::open(db_path)?;
    conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")?;

    let current_ver: i64 = conn
        .query_row("PRAGMA user_version;", [], |r| r.get(0))
        .unwrap_or(0);

    if current_ver < 1 {
        if existed {
            let bak_path = db_path.with_extension(format!("db.bak-v{current_ver}"));
            let _ = fs::copy(db_path, bak_path);
        }
        conn.execute_batch(MIGRATION_001)?;
        conn.execute(
            "INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (1, datetime('now'))",
            [],
        )?;
        conn.execute_batch("PRAGMA user_version = 1;")?;
    }

    let post_v1: i64 = conn
        .query_row("PRAGMA user_version;", [], |r| r.get(0))
        .unwrap_or(1);

    if post_v1 < 2 {
        if existed {
            let bak_path = db_path.with_extension(format!("db.bak-v{post_v1}"));
            let _ = fs::copy(db_path, bak_path);
        }
        conn.execute_batch(MIGRATION_002)?;
        conn.execute(
            "INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (2, datetime('now'))",
            [],
        )?;
        conn.execute_batch("PRAGMA user_version = 2;")?;
    }

    Ok(conn)
}

pub fn create_conversation(
    conn: &Connection,
    id: &str,
    title: &str,
    incognito: bool,
) -> Result<ConversationRecord, DbError> {
    conn.execute(
        "INSERT INTO conversations (id, title, incognito, created_at) VALUES (?1, ?2, ?3, datetime('now'))",
        params![id, title, if incognito { 1 } else { 0 }],
    )?;
    let rec = conn.query_row(
        "SELECT id, title, incognito, created_at FROM conversations WHERE id = ?1",
        params![id],
        |r| {
            Ok(ConversationRecord {
                id: r.get(0)?,
                title: r.get(1)?,
                incognito: r.get::<_, i64>(2)? != 0,
                created_at: r.get(3)?,
            })
        },
    )?;
    Ok(rec)
}

pub fn list_conversations(conn: &Connection, limit: i64) -> Result<Vec<ConversationRecord>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT id, title, incognito, created_at FROM conversations ORDER BY rowid DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], |r| {
        Ok(ConversationRecord {
            id: r.get(0)?,
            title: r.get(1)?,
            incognito: r.get::<_, i64>(2)? != 0,
            created_at: r.get(3)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn delete_conversation(conn: &Connection, id: &str) -> Result<(), DbError> {
    conn.execute("DELETE FROM messages_fts WHERE conversation_id = ?1", params![id])?;
    conn.execute("DELETE FROM conversations WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn append_message(
    conn: &Connection,
    id: &str,
    conversation_id: &str,
    role: &str,
    content: &str,
    model_id: Option<&str>,
) -> Result<MessageRecord, DbError> {
    let incognito: i64 = conn
        .query_row(
            "SELECT incognito FROM conversations WHERE id = ?1",
            params![conversation_id],
            |r| r.get(0),
        )
        .unwrap_or(0);

    if incognito != 0 {
        return Ok(MessageRecord {
            id: id.to_string(),
            conversation_id: conversation_id.to_string(),
            role: role.to_string(),
            content: content.to_string(),
            model_id: model_id.map(str::to_string),
            created_at: "incognito".to_string(),
        });
    }

    conn.execute(
        "INSERT INTO messages (id, conversation_id, role, content, model_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, datetime('now'))",
        params![id, conversation_id, role, content, model_id],
    )?;
    conn.execute(
        "INSERT INTO messages_fts (message_id, conversation_id, role, content) VALUES (?1, ?2, ?3, ?4)",
        params![id, conversation_id, role, content],
    )?;

    let rec = conn.query_row(
        "SELECT id, conversation_id, role, content, model_id, created_at FROM messages WHERE id = ?1",
        params![id],
        |r| {
            Ok(MessageRecord {
                id: r.get(0)?,
                conversation_id: r.get(1)?,
                role: r.get(2)?,
                content: r.get(3)?,
                model_id: r.get(4)?,
                created_at: r.get(5)?,
            })
        },
    )?;
    Ok(rec)
}

pub fn get_conversation_messages(
    conn: &Connection,
    conversation_id: &str,
    limit: i64,
) -> Result<Vec<MessageRecord>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT id, conversation_id, role, content, model_id, created_at
         FROM messages WHERE conversation_id = ?1 ORDER BY rowid ASC LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![conversation_id, limit], |r| {
        Ok(MessageRecord {
            id: r.get(0)?,
            conversation_id: r.get(1)?,
            role: r.get(2)?,
            content: r.get(3)?,
            model_id: r.get(4)?,
            created_at: r.get(5)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn sanitize_fts_query(raw: &str) -> String {
    let tokens: Vec<String> = raw
        .split_whitespace()
        .map(|w| w.chars().filter(|c| c.is_alphanumeric() || *c == '_').collect::<String>())
        .filter(|w| !w.is_empty())
        .collect();
    tokens.join(" OR ")
}

pub fn search_messages_fts(
    conn: &Connection,
    raw_query: &str,
    limit: i64,
) -> Result<Vec<(String, String, String)>, DbError> {
    let q = sanitize_fts_query(raw_query);
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let mut stmt = conn.prepare(
        "SELECT message_id, conversation_id, content FROM messages_fts WHERE messages_fts MATCH ?1 LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![q, limit], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn create_memory(
    conn: &Connection,
    id: &str,
    category: &str,
    content: &str,
    source_conversation_id: Option<&str>,
) -> Result<MemoryRecord, DbError> {
    conn.execute(
        "INSERT INTO memories (id, category, content, source_conversation_id, active, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 1, datetime('now'), datetime('now'))",
        params![id, category, content, source_conversation_id],
    )?;
    conn.execute(
        "INSERT INTO memories_fts (memory_id, category, content) VALUES (?1, ?2, ?3)",
        params![id, category, content],
    )?;
    let rec = conn.query_row(
        "SELECT id, category, content, source_conversation_id, active, created_at, updated_at FROM memories WHERE id = ?1",
        params![id],
        |r| {
            Ok(MemoryRecord {
                id: r.get(0)?,
                category: r.get(1)?,
                content: r.get(2)?,
                source_conversation_id: r.get(3)?,
                active: r.get::<_, i64>(4)? != 0,
                created_at: r.get(5)?,
                updated_at: r.get(6)?,
            })
        },
    )?;
    Ok(rec)
}

pub fn list_memories(conn: &Connection, limit: i64) -> Result<Vec<MemoryRecord>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT id, category, content, source_conversation_id, active, created_at, updated_at
         FROM memories WHERE active = 1 ORDER BY rowid DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], |r| {
        Ok(MemoryRecord {
            id: r.get(0)?,
            category: r.get(1)?,
            content: r.get(2)?,
            source_conversation_id: r.get(3)?,
            active: r.get::<_, i64>(4)? != 0,
            created_at: r.get(5)?,
            updated_at: r.get(6)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn search_memories_fts(
    conn: &Connection,
    raw_query: &str,
    limit: i64,
) -> Result<Vec<MemoryRecord>, DbError> {
    let q = sanitize_fts_query(raw_query);
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let mut stmt = conn.prepare(
        "SELECT m.id, m.category, m.content, m.source_conversation_id, m.active, m.created_at, m.updated_at
         FROM memories_fts f
         JOIN memories m ON m.id = f.memory_id
         WHERE memories_fts MATCH ?1 AND m.active = 1
         LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![q, limit], |r| {
        Ok(MemoryRecord {
            id: r.get(0)?,
            category: r.get(1)?,
            content: r.get(2)?,
            source_conversation_id: r.get(3)?,
            active: r.get::<_, i64>(4)? != 0,
            created_at: r.get(5)?,
            updated_at: r.get(6)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn delete_memory(conn: &Connection, id: &str) -> Result<(), DbError> {
    conn.execute("DELETE FROM memories_fts WHERE memory_id = ?1", params![id])?;
    conn.execute("DELETE FROM memories WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn fts_insert_note(conn: &Connection, id: &str, title: &str, content: &str) -> Result<(), DbError> {
    conn.execute(
        "INSERT INTO notes (id, title, content, created_at) VALUES (?1, ?2, ?3, datetime('now'))",
        params![id, title, content],
    )?;
    conn.execute(
        "INSERT INTO notes_fts (note_id, title, content) VALUES (?1, ?2, ?3)",
        params![id, title, content],
    )?;
    Ok(())
}

pub fn fts_search_notes(conn: &Connection, query: &str) -> Result<Vec<(String, String)>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT note_id, title FROM notes_fts WHERE notes_fts MATCH ?1 LIMIT 20",
    )?;
    let rows = stmt.query_map(params![query], |r| Ok((r.get(0)?, r.get(1)?)))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}
