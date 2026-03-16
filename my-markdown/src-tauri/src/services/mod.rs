pub mod note_service;
pub mod ai_service;

pub use note_service::{get_all_notes, save_note, delete_note, search_notes, NoteData};
