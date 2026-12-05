use crate::preferences::{database_path, open};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use tauri::{async_runtime::spawn_blocking, AppHandle};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    content: String,
    updated_at: Option<i64>,
}

fn read(db: &Connection, session_id: i64) -> rusqlite::Result<Note> {
    db.query_row(
        "SELECT content, updated_at FROM session_notes WHERE session_id=?1",
        [session_id],
        |row| {
            Ok(Note {
                content: row.get(0)?,
                updated_at: Some(row.get(1)?),
            })
        },
    )
    .optional()
    .map(|note| {
        note.unwrap_or(Note {
            content: String::new(),
            updated_at: None,
        })
    })
}

fn save(db: &Connection, session_id: i64, content: &str) -> Result<(), &'static str> {
    if session_id < 1 || content.len() > 1_000_000 {
        return Err("invalidNote");
    }
    let exists: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM ctf_sessions WHERE id=?1)",
            [session_id],
            |row| row.get(0),
        )
        .map_err(|_| "storageUnavailable")?;
    if !exists {
        return Err("invalidNote");
    }
    db.execute("INSERT INTO session_notes(session_id, content, updated_at) VALUES(?1, ?2, unixepoch()) ON CONFLICT(session_id) DO UPDATE SET content=excluded.content, updated_at=excluded.updated_at", params![session_id, content]).map_err(|_| "storageUnavailable")?;
    Ok(())
}

#[tauri::command]
pub async fn note_read(app: AppHandle, session_id: i64) -> Result<Note, &'static str> {
    if session_id < 1 {
        return Err("invalidNote");
    }
    let path = database_path(&app)?;
    spawn_blocking(move || {
        let db = open(&path).map_err(|_| "storageUnavailable")?;
        read(&db, session_id).map_err(|_| "storageUnavailable")
    })
    .await
    .map_err(|_| "storageUnavailable")?
}

#[tauri::command]
pub async fn note_save(
    app: AppHandle,
    session_id: i64,
    content: String,
) -> Result<(), &'static str> {
    let path = database_path(&app)?;
    spawn_blocking(move || {
        let db = open(&path).map_err(|_| "storageUnavailable")?;
        save(&db, session_id, &content)
    })
    .await
    .map_err(|_| "storageUnavailable")?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notes_survive_reopen_and_invalid_saves_preserve_content() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.sqlite3");
        let db = open(&path).unwrap();
        db.execute("INSERT INTO ctf_sessions(created_at) VALUES(1)", [])
            .unwrap();
        let id = db.last_insert_rowid();
        assert_eq!(read(&db, id).unwrap().content, "");
        save(
            &db,
            id,
            "# Observations\nÉléments d’apprentissage <script>texte</script>",
        )
        .unwrap();
        assert!(save(&db, id + 1, "invalide").is_err());
        assert!(save(&db, id, &"x".repeat(1_000_001)).is_err());
        drop(db);
        let db = open(&path).unwrap();
        let note = read(&db, id).unwrap();
        assert!(note.content.contains("Éléments d’apprentissage"));
        assert!(note.updated_at.is_some());
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM ctf_sessions", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            1
        );
    }
}
