use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{async_runtime::spawn_blocking, AppHandle, Manager};

static LOCK: Mutex<()> = Mutex::new(());

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    file_name: String,
    created_at: u64,
    size: u64,
}

fn directory(app: &AppHandle) -> Result<PathBuf, &'static str> {
    app.path()
        .app_local_data_dir()
        .map(|p| p.join("backups"))
        .map_err(|_| "backupUnavailable")
}

fn valid_name(name: &str) -> bool {
    name.strip_prefix("Cykit-")
        .and_then(|v| v.strip_suffix(".sqlite3"))
        .is_some_and(|v| !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit() || c == b'-'))
}

fn list(dir: &Path) -> Result<Vec<Backup>, &'static str> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut list = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|_| "backupUnavailable")? {
        let entry = entry.map_err(|_| "backupUnavailable")?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !valid_name(&name)
            || !entry
                .file_type()
                .map_err(|_| "backupUnavailable")?
                .is_file()
        {
            continue;
        }
        let metadata = entry.metadata().map_err(|_| "backupUnavailable")?;
        let created_at = name
            .strip_prefix("Cykit-")
            .and_then(|s| s.split('-').next())
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        list.push(Backup {
            file_name: name,
            created_at,
            size: metadata.len(),
        });
    }
    list.sort_by(|a, b| {
        b.created_at
            .cmp(&a.created_at)
            .then_with(|| b.file_name.cmp(&a.file_name))
    });
    Ok(list)
}

fn create(app: &AppHandle) -> Result<(), &'static str> {
    let path = crate::preferences::database_path(app)?;
    let db = crate::preferences::open(&path).map_err(|_| "backupUnavailable")?;
    let keep = crate::preferences::read(&db)
        .map_err(|_| "backupUnavailable")?
        .backup_keep;
    let dir = directory(app)?;
    std::fs::create_dir_all(&dir).map_err(|_| "backupUnavailable")?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "backupUnavailable")?;
    let target = dir.join(format!(
        "Cykit-{}-{:09}.sqlite3",
        now.as_secs(),
        now.subsec_nanos()
    ));
    db.backup("main", &target, None::<fn(rusqlite::backup::Progress)>)
        .map_err(|_| "backupUnavailable")?;
    for old in list(&dir)?.into_iter().skip(keep as usize) {
        std::fs::remove_file(dir.join(old.file_name)).map_err(|_| "backupUnavailable")?;
    }
    Ok(())
}

fn snapshot(source: &Path, destination: &Path) -> Result<(), &'static str> {
    let db = Connection::open_with_flags(source, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|_| "backupInvalid")?;
    let integrity: String = db
        .pragma_query_value(None, "integrity_check", |r| r.get(0))
        .map_err(|_| "backupInvalid")?;
    let version: u32 = db
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(|_| "backupInvalid")?;
    if integrity != "ok" || !matches!(version, 8 | 9) {
        return Err("backupInvalid");
    }
    db.query_row("SELECT id FROM preferences WHERE id=1", [], |r| {
        r.get::<_, i64>(0)
    })
    .map_err(|_| "backupInvalid")?;
    db.backup("main", destination, None::<fn(rusqlite::backup::Progress)>)
        .map_err(|_| "backupUnavailable")
}

pub fn apply_pending(app: &AppHandle) -> Result<(), &'static str> {
    let root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "backupUnavailable")?;
    let pending = root.join("restore.pending.sqlite3");
    if pending.exists() {
        snapshot(&pending, &root.join("cykit.sqlite3"))?;
        std::fs::remove_file(pending).map_err(|_| "backupUnavailable")?;
    }
    Ok(())
}

#[tauri::command]
pub async fn backup_list(app: AppHandle) -> Result<Vec<Backup>, &'static str> {
    spawn_blocking(move || list(&directory(&app)?))
        .await
        .map_err(|_| "backupUnavailable")?
}

#[tauri::command]
pub async fn backup_create(app: AppHandle) -> Result<(), &'static str> {
    spawn_blocking(move || {
        let _lock = LOCK.lock().map_err(|_| "backupUnavailable")?;
        create(&app)
    })
    .await
    .map_err(|_| "backupUnavailable")?
}

#[tauri::command]
pub async fn backup_automatic(app: AppHandle) -> Result<(), &'static str> {
    spawn_blocking(move || {
        let _lock = LOCK.lock().map_err(|_| "backupUnavailable")?;
        let today = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "backupUnavailable")?
            .as_secs()
            / 86400;
        if !list(&directory(&app)?)?
            .iter()
            .any(|b| b.created_at / 86400 == today)
        {
            create(&app)?;
        }
        Ok(())
    })
    .await
    .map_err(|_| "backupUnavailable")?
}

#[tauri::command]
pub async fn backup_restore(
    app: AppHandle,
    file_name: String,
    confirmed: bool,
) -> Result<(), &'static str> {
    if !confirmed || !valid_name(&file_name) {
        return Err("backupInvalid");
    }
    let guard = app.state::<crate::install::InstallState>().acquire()?;
    if app.state::<crate::terminals::Terminals>().has_terminals() {
        return Err("backupTerminalsOpen");
    }
    let clone = app.clone();
    spawn_blocking(move || {
        let _guard = guard;
        let _lock = LOCK.lock().map_err(|_| "backupUnavailable")?;
        let source = directory(&clone)?.join(file_name);
        if source
            .symlink_metadata()
            .map_err(|_| "backupInvalid")?
            .file_type()
            .is_symlink()
        {
            return Err("backupInvalid");
        }
        let pending = source
            .parent()
            .and_then(Path::parent)
            .ok_or("backupInvalid")?
            .join("restore.pending.sqlite3");
        let stage = pending.with_extension("staging");
        snapshot(&source, &stage)?;
        if let Err(error) = create(&clone) {
            let _ = std::fs::remove_file(stage);
            return Err(error);
        }
        std::fs::rename(stage, pending).map_err(|_| "backupUnavailable")?;
        Ok(())
    })
    .await
    .map_err(|_| "backupUnavailable")??;
    app.restart();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuses_paths_and_non_backup_names() {
        assert!(valid_name("Cykit-123-456.sqlite3"));
        for name in [
            "../cykit.sqlite3",
            "Cykit-../x.sqlite3",
            "C:\\data.sqlite3",
            "Cykit-.sqlite3",
        ] {
            assert!(!valid_name(name));
        }
    }
    #[test]
    fn sqlite_snapshot_restores_data_and_rejects_invalid_files() {
        let dir = tempfile::tempdir().unwrap();
        let current = dir.path().join("current.sqlite3");
        let saved = dir.path().join("saved.sqlite3");
        let db = crate::preferences::open(&current).unwrap();
        db.pragma_update(None, "journal_mode", "WAL").unwrap();
        db.execute(
            "INSERT INTO ctf_sessions(created_at,title) VALUES(1,'saved')",
            [],
        )
        .unwrap();
        snapshot(&current, &saved).unwrap();
        db.execute("UPDATE ctf_sessions SET title='changed'", [])
            .unwrap();
        drop(db);
        snapshot(&saved, &current).unwrap();
        let db = crate::preferences::open(&current).unwrap();
        assert_eq!(
            db.query_row("SELECT title FROM ctf_sessions", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            "saved"
        );
        let broken = dir.path().join("broken.sqlite3");
        std::fs::write(&broken, b"not sqlite").unwrap();
        assert!(snapshot(&broken, &current).is_err());
    }
}
