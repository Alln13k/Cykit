use crate::toolbox::Plan;
use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use serde::Serialize;
use std::{
    collections::HashMap,
    io::{Read, Write},
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{async_runtime::spawn_blocking, AppHandle, Manager};

type Input = Arc<Mutex<Box<dyn Write + Send>>>;
#[derive(Default)]
pub struct Jobs {
    inputs: Mutex<HashMap<i64, Input>>,
    secrets: Mutex<HashMap<i64, Vec<String>>>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: i64,
    pub tool: String,
    pub environment: String,
    pub action: String,
    pub status: String,
    pub stage: String,
    pub log: String,
    pub created_at: i64,
    pub exit_code: Option<i32>,
    pub verified: bool,
    pub finished_at: Option<i64>,
}
fn db(app: &AppHandle) -> Result<rusqlite::Connection, String> {
    let path = crate::preferences::database_path(app)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let db = crate::preferences::open(&path).map_err(|e| e.to_string())?;
    prepare(&db)?;
    Ok(db)
}
fn prepare(db: &rusqlite::Connection) -> Result<(), String> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS installation_jobs(id INTEGER PRIMARY KEY,tool TEXT NOT NULL,environment TEXT NOT NULL,action TEXT NOT NULL,status TEXT NOT NULL,stage TEXT NOT NULL,log TEXT NOT NULL DEFAULT '',created_at INTEGER NOT NULL,exit_code INTEGER,verified INTEGER NOT NULL DEFAULT 0)").map_err(|e|e.to_string())?;
    let has_end: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('installation_jobs') WHERE name='finished_at')",[],|r|r.get(0)).map_err(|e|e.to_string())?;
    if !has_end {
        db.execute_batch("ALTER TABLE installation_jobs ADD COLUMN finished_at INTEGER")
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
pub fn recover(app: &AppHandle) -> Result<(), String> {
    db(app)?.execute("UPDATE installation_jobs SET status='interrupted', finished_at=unixepoch(), stage='Cykit a été interrompu; vérifier le gestionnaire de paquets avant de relancer' WHERE status='running'",[]).map_err(|e|e.to_string())?;
    Ok(())
}
fn save(
    app: &AppHandle,
    id: i64,
    status: &str,
    stage: &str,
    log: &str,
    code: Option<i32>,
    verified: bool,
) {
    let mut redacted = log.to_owned();
    if let Ok(secrets) = app.state::<Jobs>().secrets.lock() {
        if let Some(values) = secrets.get(&id) {
            for secret in values {
                redacted = redacted.replace(secret, "[saisie masquée]");
            }
        }
    }
    if let Ok(db) = db(app) {
        let _=db.execute("UPDATE installation_jobs SET status=?1,stage=?2,log=?3,exit_code=?4,verified=?5,finished_at=CASE WHEN ?1='running' THEN NULL ELSE unixepoch() END WHERE id=?6",rusqlite::params![status,stage,redacted,code,verified,id]);
    }
}
pub fn start(app: AppHandle, plan: Plan) -> Result<i64, String> {
    let guard = app.state::<crate::install::InstallState>().acquire()?;
    let env = crate::environments::resolve(&plan.environment)?;
    let connection = db(&app)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs() as i64;
    connection.execute("INSERT INTO installation_jobs(tool,environment,action,status,stage,created_at) VALUES(?1,?2,?3,'running','Préparation',?4)",rusqlite::params![plan.tool,plan.environment,plan.action,now]).map_err(|e|e.to_string())?;
    let id = connection.last_insert_rowid();
    std::thread::spawn(move || {
        let _guard = guard;
        let result = (|| -> Result<(), String> {
            let pair = native_pty_system()
                .openpty(PtySize {
                    rows: 32,
                    cols: 100,
                    pixel_width: 0,
                    pixel_height: 0,
                })
                .map_err(|e| e.to_string())?;
            let mut command = if env.id == "local" {
                CommandBuilder::new(
                    crate::execution::find(&plan.program).ok_or("Gestionnaire absent")?,
                )
            } else {
                let mut c = CommandBuilder::new(crate::environments::wsl_path()?);
                c.args(["--distribution", &env.name, "--exec", &plan.program]);
                c
            };
            if env.os == "linux" {
                command = if env.id == "local" {
                    CommandBuilder::new("/bin/sh")
                } else {
                    let mut c = CommandBuilder::new(crate::environments::wsl_path()?);
                    c.args(["--distribution", &env.name, "--exec", "/bin/sh"]);
                    c
                };
                command.args([
                    "-c",
                    "stty -echo; export LC_ALL=C; exec \"$@\"",
                    "cykit",
                    &plan.program,
                ]);
            }
            if env.os == "windows" && matches!(plan.manager.as_str(), "scoop" | "choco") {
                let path = crate::execution::find(&plan.program).ok_or("Gestionnaire absent")?;
                let quote = |s: &str| format!("'{}'", s.replace('\'', "''"));
                command = CommandBuilder::new(
                    crate::execution::find("powershell.exe").ok_or("PowerShell absent")?,
                );
                command.args([
                    "-NoProfile",
                    "-Command",
                    &format!(
                        "& {} {}; exit $LASTEXITCODE",
                        quote(&path.to_string_lossy()),
                        plan.args
                            .iter()
                            .map(|s| quote(s))
                            .collect::<Vec<_>>()
                            .join(" ")
                    ),
                ]);
            } else {
                command.args(&plan.args);
            }
            command.env("LC_ALL", "C");
            let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
            let writer = Arc::new(Mutex::new(
                pair.master.take_writer().map_err(|e| e.to_string())?,
            ));
            let mut child = pair
                .slave
                .spawn_command(command)
                .map_err(|e| e.to_string())?;
            #[cfg(windows)]
            let group = match crate::process_group::ProcessGroup::attach(child.as_ref()) {
                Ok(group) => group,
                Err(_) => {
                    child.kill().ok();
                    child.wait().ok();
                    return Err("Suivi du processus indisponible".into());
                }
            };
            drop(pair.slave);
            app.state::<Jobs>()
                .inputs
                .lock()
                .map_err(|_| "Terminal occupé")?
                .insert(id, writer.clone());
            let log = Arc::new(Mutex::new(String::new()));
            let copy = log.clone();
            std::thread::spawn(move || {
                let mut buf = [0; 4096];
                while let Ok(n) = reader.read(&mut buf) {
                    if n == 0 {
                        break;
                    }
                    // This PTY displays plain logs, rather than an xterm emulator.
                    // ConPTY clients can otherwise wait indefinitely for a cursor report.
                    if buf[..n].windows(4).any(|s| s == b"\x1b[6n") {
                        if let Ok(mut input) = writer.lock() {
                            let _ = input.write_all(b"\x1b[1;1R").and_then(|_| input.flush());
                        }
                    }
                    if let Ok(mut log) = copy.lock() {
                        log.push_str(&String::from_utf8_lossy(&buf[..n]));
                        if log.len() > 65536 {
                            let mut cut = log.len() - 65536;
                            while !log.is_char_boundary(cut) {
                                cut += 1;
                            }
                            log.drain(..cut);
                        }
                    }
                }
            });
            let begin = Instant::now();
            let code = loop {
                let text = log.lock().map_err(|_| "Sortie occupée")?.clone();
                save(
                    &app,
                    id,
                    "running",
                    "Gestionnaire de paquets actif — confirmer dans le terminal si demandé",
                    &text,
                    None,
                    false,
                );
                if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                    break status.exit_code() as i32;
                }
                if begin.elapsed() > Duration::from_secs(3600) {
                    child.kill().ok();
                    child.wait().ok();
                    #[cfg(windows)]
                    group.terminate();
                    return Err("Délai dépassé. Une installation native peut continuer indépendamment; vérifier avant de recommencer.".into());
                }
                std::thread::sleep(Duration::from_millis(300));
            };
            app.state::<Jobs>()
                .inputs
                .lock()
                .map_err(|_| "Terminal occupé")?
                .remove(&id);
            save(
                &app,
                id,
                "running",
                "Vérification",
                &log.lock().unwrap_or_else(|e| e.into_inner()),
                Some(code),
                false,
            );
            let verified = if plan.manager == "apt-maintenance" {
                crate::environments::probe(&env, "dpkg", &["--audit"])
                    .is_ok_and(|(c, s)| c == 0 && s.trim().is_empty())
            } else if plan.manager == "wsl" {
                crate::wsl::verify(&plan)
            } else {
                let detection =
                    crate::toolbox::detect(crate::toolbox::get(&plan.tool)?, &env, true);
                if plan.action == "install" {
                    detection.installed == Some(true)
                } else {
                    detection.installed == Some(false)
                }
            };
            let text = log.lock().map_err(|_| "Sortie occupée")?.clone();
            save(
                &app,
                id,
                if code == 3010 {
                    "restartRequired"
                } else if code == 0 && verified {
                    "completed"
                } else {
                    "failed"
                },
                if code == 3010 {
                    "Redémarrer Windows puis actualiser le diagnostic"
                } else if verified {
                    "Résultat vérifié"
                } else {
                    "Résultat non confirmé par la détection"
                },
                &text,
                Some(code),
                verified,
            );
            Ok(())
        })();
        if let Err(error) = result {
            app.state::<Jobs>()
                .inputs
                .lock()
                .ok()
                .map(|mut i| i.remove(&id));
            if let Ok(db) = db(&app) {
                let log: String = db
                    .query_row("SELECT log FROM installation_jobs WHERE id=?1", [id], |r| {
                        r.get(0)
                    })
                    .unwrap_or_default();
                save(&app, id, "failed", &error, &log, None, false);
            }
        }
        if let Ok(mut secrets) = app.state::<Jobs>().secrets.lock() {
            secrets.remove(&id);
        }
    });
    Ok(id)
}
#[tauri::command]
pub async fn installation_start(
    app: AppHandle,
    id: String,
    environment: String,
    action: String,
    manager: String,
    confirmed: bool,
) -> Result<i64, String> {
    if !confirmed {
        return Err("Confirmation nécessaire".into());
    }
    spawn_blocking(move || {
        let plan = crate::toolbox::plan(&id, &environment, &action, &manager)?;
        start(app, plan)
    })
    .await
    .map_err(|_| "Installation indisponible".to_owned())?
}
#[tauri::command]
pub async fn installation_list(app: AppHandle) -> Result<Vec<Job>, String> {
    spawn_blocking(move||{let db=db(&app)?;let mut q=db.prepare("SELECT id,tool,environment,action,status,stage,log,created_at,exit_code,verified,finished_at FROM installation_jobs ORDER BY id DESC LIMIT 100").map_err(|e|e.to_string())?;let rows=q.query_map([],|r|Ok(Job{id:r.get(0)?,tool:r.get(1)?,environment:r.get(2)?,action:r.get(3)?,status:r.get(4)?,stage:r.get(5)?,log:r.get(6)?,created_at:r.get(7)?,exit_code:r.get(8)?,verified:r.get(9)?,finished_at:r.get(10)?})).map_err(|e|e.to_string())?;rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())}).await.map_err(|_|"Historique indisponible".to_owned())?
}
#[tauri::command]
pub fn installation_input(app: AppHandle, id: i64, data: String) -> Result<(), String> {
    if data.len() > 4096 {
        return Err("Saisie trop longue".into());
    }
    let state = app.state::<Jobs>();
    let map = state.inputs.lock().map_err(|_| "Terminal occupé")?;
    let input = map.get(&id).ok_or("Installation terminée")?;
    let value = data.trim();
    if !value.is_empty() {
        state
            .secrets
            .lock()
            .map_err(|_| "Saisie occupée")?
            .entry(id)
            .or_default()
            .push(value.to_owned());
    }
    let mut writer = input.lock().map_err(|_| "Terminal occupé")?;
    writer
        .write_all(data.as_bytes())
        .and_then(|_| writer.flush())
        .map_err(|_| "Saisie impossible".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history_survives_reopen_and_schema_preparation_is_idempotent() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("jobs.sqlite3");
        let db = crate::preferences::open(&path).unwrap();
        prepare(&db).unwrap();
        db.execute("INSERT INTO installation_jobs(tool,environment,action,status,stage,log,created_at,exit_code,verified,finished_at) VALUES('nmap','wsl:kali-linux','install','failed','Vérification','missing dependency',123,1,0,124)",[]).unwrap();
        drop(db);
        let db = crate::preferences::open(&path).unwrap();
        prepare(&db).unwrap();
        assert_eq!(
            db.query_row(
                "SELECT status || ':' || log FROM installation_jobs",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "failed:missing dependency"
        );
        assert_eq!(
            db.query_row(
                "SELECT finished_at-created_at FROM installation_jobs",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            1
        );
    }
}
