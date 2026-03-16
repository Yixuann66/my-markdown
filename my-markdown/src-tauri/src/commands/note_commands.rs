use crate::services::note_service;
use serde::{Deserialize, Serialize};
use tauri::State;
use std::sync::Mutex;

#[derive(Debug, Serialize, Deserialize)]
pub struct Note {
    pub id: Option<i64>,
    pub title: String,
    pub content: String,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[tauri::command]
pub async fn get_notes() -> Result<Vec<Note>, String> {
    note_service::get_all_notes()
        .map_err(|e| e.to_string())
        .map(|notes| notes.into_iter().map(|n| Note {
            id: Some(n.id),
            title: n.title,
            content: n.content,
            created_at: Some(n.created_at),
            updated_at: Some(n.updated_at),
        }).collect())
}

#[tauri::command]
pub async fn save_note(note: Note) -> Result<i64, String> {
    let note_data = note_service::NoteData {
        id: note.id,
        title: note.title,
        content: note.content,
    };
    note_service::save_note(note_data)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_note(id: i64) -> Result<(), String> {
    note_service::delete_note(id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn search_notes(query: String) -> Result<Vec<Note>, String> {
    note_service::search_notes(&query)
        .map_err(|e| e.to_string())
        .map(|notes| notes.into_iter().map(|n| Note {
            id: Some(n.id),
            title: n.title,
            content: n.content,
            created_at: Some(n.created_at),
            updated_at: Some(n.updated_at),
        }).collect())
}
