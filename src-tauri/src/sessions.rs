use crate::preferences::{database_path, open};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{async_runtime::spawn_blocking, AppHandle};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Session {
    id: i64,
    title: String,
    target: String,
    objective: String,
    created_at: i64,
    elapsed_seconds: i64,
    completed_at: Option<i64>,
    duration_seconds: i64,
    running_since: Option<i64>,
    alert_mask: i64,
}

fn list(connection: &Connection) -> rusqlite::Result<Vec<Session>> {
    let mut statement = connection.prepare(
        "SELECT id, title, target, objective, created_at, elapsed_seconds, completed_at, duration_seconds, running_since, alert_mask FROM ctf_sessions ORDER BY id DESC",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(Session {
            id: row.get(0)?,
            title: row.get(1)?,
            target: row.get(2)?,
            objective: row.get(3)?,
            created_at: row.get(4)?,
            elapsed_seconds: row.get(5)?,
            completed_at: row.get(6)?,
            duration_seconds: row.get(7)?,
            running_since: row.get(8)?,
            alert_mask: row.get(9)?,
        })
    })?;
    rows.collect()
}

#[tauri::command]
pub async fn session_list(app: AppHandle) -> Result<Vec<Session>, &'static str> {
    let path = database_path(&app)?;
    spawn_blocking(move || {
        std::fs::create_dir_all(path.parent().ok_or("storageUnavailable")?)
            .map_err(|_| "storageUnavailable")?;
        let db = open(&path).map_err(|_| "storageUnavailable")?;
        list(&db).map_err(|_| "storageUnavailable")
    })
    .await
    .map_err(|_| "storageUnavailable")?
}

#[tauri::command]
pub async fn session_create(app: AppHandle) -> Result<Session, &'static str> {
    let path = database_path(&app)?;
    spawn_blocking(move || {
        std::fs::create_dir_all(path.parent().ok_or("storageUnavailable")?)
            .map_err(|_| "storageUnavailable")?;
        let db = open(&path).map_err(|_| "storageUnavailable")?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "storageUnavailable")?
            .as_secs() as i64;
        db.execute("INSERT INTO ctf_sessions (created_at) VALUES (?1)", [now])
            .map_err(|_| "storageUnavailable")?;
        list(&db)
            .map_err(|_| "storageUnavailable")?
            .into_iter()
            .find(|item| item.id == db.last_insert_rowid())
            .ok_or("storageUnavailable")
    })
    .await
    .map_err(|_| "storageUnavailable")?
}

#[tauri::command]
pub async fn session_save(app: AppHandle, session: Session) -> Result<(), &'static str> {
    if session.id < 1
        || session.title.len() > 200
        || session.target.len() > 500
        || session.objective.len() > 10000
        || session.elapsed_seconds < 0
    {
        return Err("invalidSession");
    }
    let path = database_path(&app)?;
    spawn_blocking(move || {
        let db = open(&path).map_err(|_| "storageUnavailable")?;
        let changed = db.execute(
            "UPDATE ctf_sessions SET title=?1,target=?2,objective=?3,elapsed_seconds=MAX(elapsed_seconds,?4),completed_at=?5 WHERE id=?6",
            params![session.title, session.target, session.objective, session.elapsed_seconds, session.completed_at, session.id],
        ).map_err(|_| "storageUnavailable")?;
        if changed != 1 { return Err("sessionNotFound"); }
        Ok(())
    }).await.map_err(|_| "storageUnavailable")?
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimerState {
    elapsed_seconds: i64,
    duration_seconds: i64,
    running: bool,
    alerts: Vec<String>,
}

fn now() -> Result<i64, &'static str> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs() as i64)
        .map_err(|_| "storageUnavailable")
}

fn checkpoint(
    db: &mut Connection,
    id: i64,
    action: &str,
    duration: Option<i64>,
    timestamp: i64,
) -> Result<TimerState, &'static str> {
    let tx = db
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|_| "storageUnavailable")?;
    let (elapsed, old_duration, running_since, mut mask, completed_at): (i64, i64, Option<i64>, i64, Option<i64>) = tx.query_row(
        "SELECT elapsed_seconds, duration_seconds, running_since, alert_mask, completed_at FROM ctf_sessions WHERE id=?1",
        [id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?))
    ).map_err(|_| "sessionNotFound")?;
    if completed_at.is_some() && action == "start" {
        return Err("sessionCompleted");
    }
    let current = elapsed
        .saturating_add(running_since.map_or(0, |since| timestamp.saturating_sub(since).max(0)));
    let duration = duration.unwrap_or(old_duration);
    if !(60..=604800).contains(&duration) {
        return Err("invalidSession");
    }
    if action == "duration" && running_since.is_some() {
        return Err("timerRunning");
    }
    let names = ["half", "15", "5", "30"];
    let mut alerts = Vec::new();
    if running_since.is_some() {
        for name in crate::timer::crossed(elapsed as u64, current as u64, old_duration as u64) {
            let bit = 1_i64 << names.iter().position(|item| *item == name).unwrap();
            if mask & bit == 0 {
                mask |= bit;
                alerts.push(name.to_string());
            }
        }
    }
    let next_running = match action {
        "start" => Some(timestamp),
        "pause" => None,
        "tick" => running_since.map(|_| timestamp),
        "duration" => None,
        _ => return Err("invalidSession"),
    };
    tx.execute("UPDATE ctf_sessions SET elapsed_seconds=?1,duration_seconds=?2,running_since=?3,alert_mask=?4 WHERE id=?5",
        params![current, duration, next_running, mask, id]).map_err(|_| "storageUnavailable")?;
    tx.commit().map_err(|_| "storageUnavailable")?;
    Ok(TimerState {
        elapsed_seconds: current,
        duration_seconds: duration,
        running: next_running.is_some(),
        alerts,
    })
}

#[tauri::command]
pub async fn timer_checkpoint(
    app: AppHandle,
    id: i64,
    action: String,
    duration: Option<i64>,
) -> Result<TimerState, &'static str> {
    if id < 1 {
        return Err("invalidSession");
    }
    let path = database_path(&app)?;
    spawn_blocking(move || {
        let mut db = open(&path).map_err(|_| "storageUnavailable")?;
        checkpoint(&mut db, id, &action, duration, now()?)
    })
    .await
    .map_err(|_| "storageUnavailable")?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_survives_reopen_and_does_not_repeat_alerts() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("session.sqlite3");
        let mut db = open(&path).unwrap();
        db.execute("INSERT INTO ctf_sessions(created_at) VALUES (0)", [])
            .unwrap();
        checkpoint(&mut db, 1, "duration", Some(60), 100).unwrap();
        checkpoint(&mut db, 1, "start", None, 100).unwrap();
        let result = checkpoint(&mut db, 1, "tick", None, 131).unwrap();
        assert_eq!(result.elapsed_seconds, 31);
        assert_eq!(result.alerts, vec!["half", "30"]);
        drop(db);
        let mut db = open(&path).unwrap();
        let result = checkpoint(&mut db, 1, "pause", None, 134).unwrap();
        assert_eq!(result.elapsed_seconds, 34);
        assert!(result.alerts.is_empty());
        checkpoint(&mut db, 1, "duration", Some(120), 134).unwrap();
        checkpoint(&mut db, 1, "start", None, 134).unwrap();
        let result = checkpoint(&mut db, 1, "tick", None, 200).unwrap();
        assert!(result.alerts.is_empty());
    }
}
