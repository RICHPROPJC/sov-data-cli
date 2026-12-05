use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use serde_json::Value;

pub struct MemorySqlite {
    conn: Connection,
}

impl MemorySqlite {
    pub fn new<P: AsRef<Path>>(db_path: P) -> Result<Self> {
        let conn = Connection::open(db_path).context("Failed to open SQLite database")?;
        
        // Initialize schema exactly matching Python MemBus
        conn.execute(
            "CREATE TABLE IF NOT EXISTS memories (
                id TEXT PRIMARY KEY,
                content TEXT NOT NULL,
                tags TEXT NOT NULL,
                importance REAL NOT NULL,
                access_count INTEGER NOT NULL DEFAULT 0,
                created_at REAL NOT NULL,
                last_accessed REAL NOT NULL,
                source TEXT NOT NULL,
                metadata TEXT
            )",
            [],
        ).context("Failed to create memories table")?;

        Ok(Self { conn })
    }

    pub fn insert_memory(
        &self,
        id: &str,
        content: &str,
        tags_json: &str,
        importance: f64,
        now: f64,
        source: &str,
        metadata_json: &str,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO memories (id, content, tags, importance, access_count, created_at, last_accessed, source, metadata) 
             VALUES (?1, ?2, ?3, ?4, 0, ?5, ?5, ?6, ?7)",
            params![id, content, tags_json, importance, now, source, metadata_json],
        ).context("Failed to insert memory into SQLite")?;
        Ok(())
    }

    pub fn get_memory(&self, id: &str) -> Result<Option<Value>> {
        let mut stmt = self.conn.prepare("SELECT * FROM memories WHERE id = ?1")?;
        let row = stmt.query_row(params![id], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, String>(0)?,
                "content": row.get::<_, String>(1)?,
                "tags": row.get::<_, String>(2)?,
                "importance": row.get::<_, f64>(3)?,
                "access_count": row.get::<_, i64>(4)?,
                "created_at": row.get::<_, f64>(5)?,
                "last_accessed": row.get::<_, f64>(6)?,
                "source": row.get::<_, String>(7)?,
                "metadata": row.get::<_, String>(8)?
            }))
        }).optional()?;
        Ok(row)
    }

    pub fn list_memories(&self, limit: usize, offset: usize) -> Result<Vec<Value>> {
        let mut stmt = self.conn.prepare("SELECT * FROM memories ORDER BY created_at DESC LIMIT ?1 OFFSET ?2")?;
        let rows = stmt.query_map(params![limit as i64, offset as i64], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, String>(0)?,
                "content": row.get::<_, String>(1)?,
                "tags": row.get::<_, String>(2)?,
                "importance": row.get::<_, f64>(3)?,
                "access_count": row.get::<_, i64>(4)?,
                "created_at": row.get::<_, f64>(5)?,
                "last_accessed": row.get::<_, f64>(6)?,
                "source": row.get::<_, String>(7)?,
                "metadata": row.get::<_, String>(8)?
            }))
        })?;

        let mut memories = Vec::new();
        for row in rows {
            if let Ok(mem) = row {
                memories.push(mem);
            }
        }
        Ok(memories)
    }

    pub fn delete_memory(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM memories WHERE id = ?1", params![id])?;
        Ok(())
    }
}
