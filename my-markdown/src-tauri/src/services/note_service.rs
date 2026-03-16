use crate::db;
use rusqlite::Result;

#[derive(Debug)]
pub struct NoteData {
    pub id: Option<i64>,
    pub title: String,
    pub content: String,
}

#[derive(Debug)]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

pub fn get_all_notes() -> Result<Vec<Note>> {
    let conn = db::get_connection()?;
    let mut stmt = conn.prepare(
        "SELECT id, title, content, created_at, updated_at FROM notes ORDER BY updated_at DESC"
    )?;

    let notes = stmt.query_map([], |row| {
        Ok(Note {
            id: row.get(0)?,
            title: row.get(1)?,
            content: row.get(2)?,
            created_at: row.get(3)?,
            updated_at: row.get(4)?,
        })
    })?
    .collect::<Result<Vec<_>>>()?;

    Ok(notes)
}

pub fn save_note(note: NoteData) -> Result<i64> {
    let conn = db::get_connection()?;

    if let Some(id) = note.id {
        // Update existing note
        conn.execute(
            "UPDATE notes SET title = ?1, content = ?2, updated_at = datetime('now') WHERE id = ?3",
            [&note.title, &note.content, &id.to_string()],
        )?;
        Ok(id)
    } else {
        // Insert new note
        conn.execute(
            "INSERT INTO notes (title, content) VALUES (?1, ?2)",
            [&note.title, &note.content],
        )?;
        Ok(conn.last_insert_rowid())
    }
}

pub fn delete_note(id: i64) -> Result<()> {
    let conn = db::get_connection()?;
    conn.execute("DELETE FROM notes WHERE id = ?1", [&id.to_string()])?;
    Ok(())
}

pub fn search_notes(query: &str) -> Result<Vec<Note>> {
    let conn = db::get_connection()?;
    let search_pattern = format!("%{}%", query);

    let mut stmt = conn.prepare(
        "SELECT id, title, content, created_at, updated_at
         FROM notes
         WHERE title LIKE ?1 OR content LIKE ?1
         ORDER BY updated_at DESC"
    )?;

    let notes = stmt.query_map([&search_pattern], |row| {
        Ok(Note {
            id: row.get(0)?,
            title: row.get(1)?,
            content: row.get(2)?,
            created_at: row.get(3)?,
            updated_at: row.get(4)?,
        })
    })?
    .collect::<Result<Vec<_>>>()?;

    Ok(notes)
}
