use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::{async_runtime::spawn_blocking, AppHandle, Manager};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Preferences {
    locale: String,
    accent: String,
    weekly_goal_minutes: u16,
    notifications: bool,
    browser: bool,
    #[serde(default)]
    appearance: crate::appearance::Appearance,
    #[serde(default = "default_backup_keep")]
    pub backup_keep: u8,
    #[serde(default = "default_check_updates")]
    pub check_updates: bool,
}

fn default_backup_keep() -> u8 {
    10
}
fn default_check_updates() -> bool {
    true
}

impl Preferences {
    fn is_valid(&self) -> bool {
        matches!(self.locale.as_str(), "fr" | "en")
            && self.accent.len() == 7
            && self.accent.starts_with('#')
            && self.accent.as_bytes()[1..]
                .iter()
                .all(u8::is_ascii_hexdigit)
            && (15..=10_080).contains(&self.weekly_goal_minutes)
            && (1..=90).contains(&self.backup_keep)
            && self.appearance.is_valid()
    }
}

pub(crate) fn database_path(app: &AppHandle) -> Result<PathBuf, &'static str> {
    let path = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "storageUnavailable")?;
    let parent = path.parent().ok_or("storageUnavailable")?;
    let legacy = parent
        .join("io.github.7myo.cylearn")
        .join("cylearn.sqlite3");
    let current = path.join("cykit.sqlite3");
    migrate_legacy_database(&current, &legacy)?;
    Ok(current)
}

fn migrate_legacy_database(current: &Path, legacy: &Path) -> Result<(), &'static str> {
    if current.exists() || !legacy.exists() {
        return Ok(());
    }
    let directory = current.parent().ok_or("storageUnavailable")?;
    std::fs::create_dir_all(directory).map_err(|_| "storageUnavailable")?;
    std::fs::copy(legacy, current).map_err(|_| "storageUnavailable")?;
    if open(current).is_err() {
        let _ = std::fs::remove_file(current);
        return Err("storageUnavailable");
    }
    Ok(())
}

pub(crate) fn open(path: &Path) -> rusqlite::Result<Connection> {
    let mut connection = Connection::open(path)?;
    connection.busy_timeout(Duration::from_secs(2))?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let schema: u32 = transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
    match schema {
        0 => transaction.execute_batch(
            "CREATE TABLE preferences (
                id INTEGER PRIMARY KEY CHECK(id = 1),
                locale TEXT NOT NULL CHECK(locale IN ('fr', 'en')),
                accent TEXT NOT NULL CHECK(length(accent) = 7),
                weekly_goal_minutes INTEGER NOT NULL CHECK(weekly_goal_minutes BETWEEN 15 AND 10080),
                notifications INTEGER NOT NULL CHECK(notifications IN (0, 1)),
                browser INTEGER NOT NULL CHECK(browser IN (0, 1))
            );
            INSERT INTO preferences VALUES (1, 'fr', '#3D9BFF', 120, 1, 1);
            PRAGMA user_version = 1;",
        )?,
        1..=9 => {}
        _ => return Err(rusqlite::Error::InvalidQuery),
    }
    if schema < 2 {
        transaction.execute_batch(
            "CREATE TABLE ctf_sessions (
                id INTEGER PRIMARY KEY,
                title TEXT NOT NULL DEFAULT '',
                target TEXT NOT NULL DEFAULT '',
                objective TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL,
                elapsed_seconds INTEGER NOT NULL DEFAULT 0 CHECK(elapsed_seconds >= 0),
                completed_at INTEGER
            );
            PRAGMA user_version = 2;",
        )?;
    }
    if schema < 3 {
        transaction.execute_batch(
            "ALTER TABLE ctf_sessions ADD COLUMN duration_seconds INTEGER NOT NULL DEFAULT 3600;
             ALTER TABLE ctf_sessions ADD COLUMN running_since INTEGER;
             ALTER TABLE ctf_sessions ADD COLUMN alert_mask INTEGER NOT NULL DEFAULT 0;
             PRAGMA user_version = 3;",
        )?;
    }
    if schema < 4 {
        transaction.execute_batch(
            "CREATE TABLE terminal_layouts (
                session_id INTEGER NOT NULL REFERENCES ctf_sessions(id) ON DELETE CASCADE,
                position INTEGER NOT NULL,
                x INTEGER NOT NULL,
                y INTEGER NOT NULL,
                width INTEGER NOT NULL,
                height INTEGER NOT NULL,
                PRIMARY KEY(session_id, position)
            );
            PRAGMA user_version = 4;",
        )?;
    }
    if schema < 5 {
        transaction.execute_batch(
            "CREATE TABLE session_notes (
                session_id INTEGER PRIMARY KEY REFERENCES ctf_sessions(id) ON DELETE CASCADE,
                content TEXT NOT NULL DEFAULT '',
                updated_at INTEGER NOT NULL
            );
            PRAGMA user_version = 5;",
        )?;
    }
    if schema < 6 {
        transaction.execute_batch("ALTER TABLE terminal_layouts ADD COLUMN kind TEXT NOT NULL DEFAULT 'system' CHECK(kind IN ('system','powershell','cmd')); PRAGMA user_version = 6;")?;
    }
    if schema < 7 {
        transaction.execute_batch(
            "CREATE TABLE tool_favorites(tool_id TEXT PRIMARY KEY); PRAGMA user_version = 7;",
        )?;
    }
    if schema < 8 {
        let accent: String =
            transaction.query_row("SELECT accent FROM preferences WHERE id=1", [], |row| {
                row.get(0)
            })?;
        let mut appearance = crate::appearance::Appearance::default();
        if schema != 0 {
            appearance.theme = "dark".into();
            if !accent.eq_ignore_ascii_case("#3d9bff") {
                appearance.app_theme = "custom".into();
                appearance.custom_theme.primary = accent;
            }
        }
        transaction.execute_batch("ALTER TABLE preferences ADD COLUMN appearance TEXT NOT NULL DEFAULT '{}'; ALTER TABLE preferences ADD COLUMN backup_keep INTEGER NOT NULL DEFAULT 10 CHECK(backup_keep BETWEEN 1 AND 90); ALTER TABLE preferences ADD COLUMN check_updates INTEGER NOT NULL DEFAULT 1 CHECK(check_updates IN (0,1)); PRAGMA user_version=8;")?;
        let value = serde_json::to_string(&appearance)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        transaction.execute("UPDATE preferences SET appearance=?1 WHERE id=1", [value])?;
    }
    if schema < 9 {
        transaction.execute_batch("ALTER TABLE terminal_layouts RENAME TO terminal_layouts_old; CREATE TABLE terminal_layouts(session_id INTEGER NOT NULL REFERENCES ctf_sessions(id) ON DELETE CASCADE,position INTEGER NOT NULL,x INTEGER NOT NULL,y INTEGER NOT NULL,width INTEGER NOT NULL,height INTEGER NOT NULL,kind TEXT NOT NULL DEFAULT 'system',cwd TEXT NOT NULL DEFAULT '',PRIMARY KEY(session_id,position)); INSERT INTO terminal_layouts(session_id,position,x,y,width,height,kind) SELECT session_id,position,x,y,width,height,kind FROM terminal_layouts_old; DROP TABLE terminal_layouts_old; PRAGMA user_version=9;")?;
    }
    transaction.commit()?;
    Ok(connection)
}

pub(crate) fn read(connection: &Connection) -> rusqlite::Result<Preferences> {
    connection.query_row(
        "SELECT locale, accent, weekly_goal_minutes, notifications, browser, appearance, backup_keep, check_updates FROM preferences WHERE id = 1",
        [],
        |row| Ok(Preferences {
            locale: row.get(0)?,
            accent: row.get(1)?,
            weekly_goal_minutes: row.get(2)?,
            notifications: row.get(3)?,
            browser: row.get(4)?,
            appearance: serde_json::from_str(&row.get::<_, String>(5)?).map_err(|e| rusqlite::Error::FromSqlConversionFailure(5, rusqlite::types::Type::Text, Box::new(e)))?,
            backup_keep: row.get(6)?,
            check_updates: row.get(7)?,
        }),
    )
}

fn write(connection: &Connection, preferences: &Preferences) -> Result<(), &'static str> {
    if !preferences.is_valid() {
        return Err("invalidPreferences");
    }
    connection.execute(
        "UPDATE preferences SET locale = ?1, accent = ?2, weekly_goal_minutes = ?3, notifications = ?4, browser = ?5, backup_keep = ?6, check_updates = ?7 WHERE id = 1",
        params![
            preferences.locale,
            preferences.accent,
            preferences.weekly_goal_minutes,
            preferences.notifications,
            preferences.browser,
            preferences.backup_keep,
            preferences.check_updates,
        ],
    ).map_err(|_| "storageUnavailable")?;
    Ok(())
}

#[tauri::command]
pub async fn preferences_read(app: AppHandle) -> Result<Preferences, &'static str> {
    let path = database_path(&app)?;
    spawn_blocking(move || {
        let directory = path.parent().ok_or("storageUnavailable")?;
        std::fs::create_dir_all(directory).map_err(|_| "storageUnavailable")?;
        let connection = open(&path).map_err(|_| "storageUnavailable")?;
        read(&connection).map_err(|_| "storageUnavailable")
    })
    .await
    .map_err(|_| "storageUnavailable")?
}

#[tauri::command]
pub async fn preferences_save(
    app: AppHandle,
    mut preferences: Preferences,
) -> Result<Preferences, &'static str> {
    if !preferences.is_valid() {
        return Err("invalidPreferences");
    }
    preferences.accent.make_ascii_uppercase();
    let path = database_path(&app)?;
    spawn_blocking(move || {
        let connection = open(&path).map_err(|_| "storageUnavailable")?;
        write(&connection, &preferences)?;
        read(&connection).map_err(|_| "storageUnavailable")
    })
    .await
    .map_err(|_| "storageUnavailable")?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema8_upgrade_preserves_workspaces_and_layouts() {
        let temporary = tempfile::tempdir().unwrap();
        let path = temporary.path().join("v8.sqlite3");
        let db = open(&path).unwrap();
        let before = read(&db).unwrap();
        db.execute_batch("INSERT INTO ctf_sessions(id,title,target,objective,created_at,elapsed_seconds) VALUES(1,'Saved CTF','lab','notes',123,456);
            INSERT INTO session_notes VALUES(1,'Important notes',123);
            INSERT INTO tool_favorites VALUES('wireshark');
            DROP TABLE terminal_layouts;
            CREATE TABLE terminal_layouts(session_id INTEGER NOT NULL REFERENCES ctf_sessions(id) ON DELETE CASCADE,position INTEGER NOT NULL,x INTEGER NOT NULL,y INTEGER NOT NULL,width INTEGER NOT NULL,height INTEGER NOT NULL,kind TEXT NOT NULL DEFAULT 'system' CHECK(kind IN ('system','powershell','cmd')),PRIMARY KEY(session_id,position));
            INSERT INTO terminal_layouts VALUES(1,0,10,20,350,210,'cmd');
            CREATE TABLE rootme_test_payload(key TEXT PRIMARY KEY,value TEXT);
            INSERT INTO rootme_test_payload VALUES('cache','untouched');
            PRAGMA user_version=8;").unwrap();
        drop(db);
        let db = open(&path).unwrap();
        assert_eq!(read(&db).unwrap(), before);
        let layout: (String, String, i32, i32) = db
            .query_row("SELECT kind,cwd,x,y FROM terminal_layouts", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })
            .unwrap();
        assert_eq!(layout, ("cmd".into(), "".into(), 10, 20));
        assert_eq!(
            db.query_row("SELECT content FROM session_notes", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            "Important notes"
        );
        assert_eq!(
            db.query_row("SELECT elapsed_seconds FROM ctf_sessions", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            456
        );
        assert_eq!(
            db.query_row("SELECT value FROM rootme_test_payload", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            "untouched"
        );
        db.execute(
            "UPDATE terminal_layouts SET kind='wsl:kali-linux',cwd='/home/ctf'",
            [],
        )
        .unwrap();
        assert_eq!(
            db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "ok"
        );
    }

    #[test]
    fn migrates_existing_preferences_without_losing_them() {
        let temporary = tempfile::tempdir().unwrap();
        let path = temporary.path().join("old.sqlite3");
        let connection = Connection::open(&path).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE preferences (id INTEGER PRIMARY KEY, locale TEXT NOT NULL,
             accent TEXT NOT NULL, weekly_goal_minutes INTEGER NOT NULL,
             notifications INTEGER NOT NULL, browser INTEGER NOT NULL);
             INSERT INTO preferences VALUES (1, 'en', '#123456', 90, 1, 0);
             PRAGMA user_version = 1;",
            )
            .unwrap();
        drop(connection);
        let migrated = open(&path).unwrap();
        assert_eq!(read(&migrated).unwrap().accent, "#123456");
        assert_eq!(read(&migrated).unwrap().appearance.app_theme, "custom");
        assert_eq!(
            read(&migrated).unwrap().appearance.custom_theme.primary,
            "#123456"
        );
        assert_eq!(read(&migrated).unwrap().appearance.theme, "dark");
        let version: u32 = migrated
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, 9);
        let count: u32 = migrated
            .query_row("SELECT COUNT(*) FROM ctf_sessions", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn reopens_the_same_preferences_from_disk() {
        let temporary = tempfile::tempdir().unwrap();
        let path = temporary.path().join("preferences.sqlite3");
        let connection = open(&path).unwrap();
        let mut preferences = read(&connection).unwrap();
        assert_eq!(preferences.locale, "fr");
        assert_eq!(preferences.weekly_goal_minutes, 120);
        preferences.locale = "en".into();
        preferences.accent = "#64E2B8".into();
        preferences.weekly_goal_minutes = 75;
        preferences.browser = false;
        write(&connection, &preferences).unwrap();
        drop(connection);
        assert_eq!(read(&open(&path).unwrap()).unwrap(), preferences);
    }

    #[test]
    fn appearance_persists_independently_from_general_settings() {
        let temporary = tempfile::tempdir().unwrap();
        let path = temporary.path().join("settings.sqlite3");
        let db = open(&path).unwrap();
        let general = read(&db).unwrap();
        let mut appearance = crate::appearance::Appearance {
            app_theme: "ocean".into(),
            ..Default::default()
        };
        appearance.custom_theme.radius = 80;
        db.execute(
            "UPDATE preferences SET appearance=?1 WHERE id=1",
            [serde_json::to_string(&appearance).unwrap()],
        )
        .unwrap();
        write(&db, &general).unwrap();
        drop(db);
        assert_eq!(read(&open(&path).unwrap()).unwrap().appearance, appearance);
        appearance.custom_theme.primary = "url(unsafe)".into();
        assert!(!appearance.is_valid());
    }

    #[test]
    fn rejects_invalid_changes_and_preserves_the_saved_row() {
        let temporary = tempfile::tempdir().unwrap();
        let connection = open(&temporary.path().join("preferences.sqlite3")).unwrap();
        let original = read(&connection).unwrap();
        let mut invalid = original.clone();
        invalid.accent = "#1A2;()".into();
        assert_eq!(write(&connection, &invalid), Err("invalidPreferences"));
        invalid.accent = "#FFFFFF".into();
        invalid.weekly_goal_minutes = 0;
        assert_eq!(write(&connection, &invalid), Err("invalidPreferences"));
        assert_eq!(read(&connection).unwrap(), original);
    }

    #[test]
    fn copies_existing_sessions_notes_and_preferences_to_the_cykit_store() {
        let temporary = tempfile::tempdir().unwrap();
        let legacy = temporary
            .path()
            .join("io.github.7myo.cylearn")
            .join("cylearn.sqlite3");
        let current = temporary
            .path()
            .join("io.github.alln13k.cykit")
            .join("cykit.sqlite3");
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        let connection = open(&legacy).unwrap();
        let mut preferences = read(&connection).unwrap();
        preferences.locale = "en".into();
        preferences.accent = "#64E2B8".into();
        write(&connection, &preferences).unwrap();
        connection
            .execute(
                "INSERT INTO ctf_sessions(title, target, objective, created_at) VALUES('Saved challenge', 'lab', 'investigate', 123)",
                [],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO session_notes(session_id, content, updated_at) VALUES(1, 'saved notes', 123)",
                [],
            )
            .unwrap();
        drop(connection);

        migrate_legacy_database(&current, &legacy).unwrap();
        let migrated = open(&current).unwrap();
        assert_eq!(read(&migrated).unwrap(), preferences);
        let session: (String, String) = migrated
            .query_row(
                "SELECT title, content FROM ctf_sessions JOIN session_notes ON id = session_id WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(session, ("Saved challenge".into(), "saved notes".into()));
        assert!(legacy.exists());

        let updated = read(&migrated).unwrap();
        write(&migrated, &updated).unwrap();
        migrate_legacy_database(&current, &legacy).unwrap();
        assert_eq!(read(&open(&current).unwrap()).unwrap(), updated);
    }
}

#[tauri::command]
pub async fn appearance_save(
    app: AppHandle,
    appearance: crate::appearance::Appearance,
) -> Result<crate::appearance::Appearance, &'static str> {
    if !appearance.is_valid() {
        return Err("invalidAppearance");
    }
    let path = database_path(&app)?;
    spawn_blocking(move || {
        let db = open(&path).map_err(|_| "storageUnavailable")?;
        let value = serde_json::to_string(&appearance).map_err(|_| "invalidAppearance")?;
        db.execute("UPDATE preferences SET appearance=?1 WHERE id=1", [value])
            .map_err(|_| "storageUnavailable")?;
        Ok(appearance)
    })
    .await
    .map_err(|_| "storageUnavailable")?
}
