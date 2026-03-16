use rusqlite::{Connection, Result};
use std::path::PathBuf;
use std::env;

const DB_NAME: &str = "notes.db";

pub fn get_db_path() -> PathBuf {
    let mut path = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    path.push(DB_NAME);
    path
}

pub fn init_db() -> Result<()> {
    let db_path = get_db_path();
    let conn = Connection::open(db_path)?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS notes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;

    // Create index for search
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_notes_title ON notes(title)",
        [],
    )?;

    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_notes_content ON notes(content)",
        [],
    )?;

    Ok(())
}

pub fn get_connection() -> Result<Connection> {
    let db_path = get_db_path();
    Connection::open(db_path)
}
