use crate::preferences::{database_path, open};
use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use tauri::{async_runtime::spawn_blocking, AppHandle, Manager, State};

const MAX_TERMINALS: usize = 8;
const OUTPUT_LIMIT: usize = 1024 * 1024;
const READ_LIMIT: usize = 32 * 1024;

#[derive(Default)]
struct Output {
    bytes: VecDeque<u8>,
    truncated: bool,
}

struct Terminal {
    master: Box<dyn MasterPty + Send>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
    input: SyncSender<Vec<u8>>,
    output: Arc<Mutex<Output>>,
    #[cfg(windows)]
    group: crate::process_group::ProcessGroup,
    #[cfg(unix)]
    group: Option<i32>,
}

impl Drop for Terminal {
    fn drop(&mut self) {
        #[cfg(windows)]
        self.group.terminate();
        #[cfg(unix)]
        if let Some(group) = self
            .group
            .filter(|group| *group > 1 && *group != unsafe { libc::getpgrp() })
        {
            unsafe {
                libc::kill(-group, libc::SIGHUP);
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Default)]
pub struct Terminals {
    next: AtomicU64,
    slots: Mutex<HashMap<u64, Terminal>>,
}

impl Terminals {
    pub fn has_terminals(&self) -> bool {
        self.slots
            .try_lock()
            .map(|slots| !slots.is_empty())
            .unwrap_or(true)
    }

    pub fn close_all(&self) -> Result<(), &'static str> {
        self.slots
            .lock()
            .map_err(|_| "terminalUnavailable")?
            .clear();
        Ok(())
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalOutput {
    data: Vec<u8>,
    truncated: bool,
    exited: bool,
}

fn shell(kind: &str) -> Result<CommandBuilder, &'static str> {
    if kind.starts_with("wsl:") {
        let env = crate::environments::resolve(kind).map_err(|_| "invalidShell")?;
        let mut command = CommandBuilder::new(
            crate::environments::wsl_path().map_err(|_| "terminalUnavailable")?,
        );
        command.args(["--distribution", &env.name]);
        return Ok(command);
    }
    if !matches!(kind, "system" | "powershell" | "cmd") {
        return Err("invalidShell");
    }
    #[cfg(windows)]
    let executable = {
        let system = std::env::var_os("SystemRoot")
            .map(std::path::PathBuf::from)
            .ok_or("terminalUnavailable")?
            .join("System32");
        if kind == "cmd" {
            system.join("cmd.exe")
        } else {
            system
                .join("WindowsPowerShell")
                .join("v1.0")
                .join("powershell.exe")
        }
    };
    #[cfg(unix)]
    if kind != "system" {
        return Err("shellUnsupported");
    }
    #[cfg(unix)]
    let executable = std::env::var_os("SHELL")
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| std::path::PathBuf::from("/bin/sh"));
    if !executable.is_file() {
        return Err("terminalUnavailable");
    }
    Ok(CommandBuilder::new(executable))
}

#[cfg(test)]
fn create_process(kind: &str) -> Result<Terminal, &'static str> {
    create_process_command(shell(kind)?)
}

fn create_process_command(command: CommandBuilder) -> Result<Terminal, &'static str> {
    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|_| "terminalUnavailable")?;
    let mut reader = pair
        .master
        .try_clone_reader()
        .map_err(|_| "terminalUnavailable")?;
    let mut writer = pair
        .master
        .take_writer()
        .map_err(|_| "terminalUnavailable")?;
    #[allow(unused_mut)]
    let mut child = pair
        .slave
        .spawn_command(command)
        .map_err(|_| "terminalUnavailable")?;
    #[cfg(windows)]
    let group = match crate::process_group::ProcessGroup::attach(child.as_ref()) {
        Ok(group) => group,
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err("terminalUnavailable");
        }
    };
    #[cfg(unix)]
    let group = pair.master.process_group_leader();
    drop(pair.slave);
    let output = Arc::new(Mutex::new(Output::default()));
    let output_copy = Arc::clone(&output);
    std::thread::spawn(move || {
        let mut buffer = [0_u8; 8192];
        while let Ok(size) = reader.read(&mut buffer) {
            if size == 0 {
                break;
            }
            let Ok(mut output) = output_copy.lock() else {
                break;
            };
            for byte in &buffer[..size] {
                if output.bytes.len() == OUTPUT_LIMIT {
                    output.bytes.pop_front();
                    output.truncated = true;
                }
                output.bytes.push_back(*byte);
            }
        }
    });
    let (input, receiver) = sync_channel::<Vec<u8>>(32);
    std::thread::spawn(move || {
        while let Ok(bytes) = receiver.recv() {
            if writer.write_all(&bytes).is_err() {
                break;
            }
            if writer.flush().is_err() {
                break;
            }
        }
    });
    Ok(Terminal {
        master: pair.master,
        child,
        input,
        output,
        group,
    })
}

#[tauri::command]
pub async fn terminal_create(
    app: AppHandle,
    session_id: i64,
    kind: Option<String>,
    cwd: Option<String>,
) -> Result<u64, &'static str> {
    if session_id < 1 {
        return Err("invalidSession");
    }
    spawn_blocking(move || {
        let _guard = app.state::<crate::install::InstallState>().acquire()?;
        let db = open(&database_path(&app)?).map_err(|_| "storageUnavailable")?;
        let exists: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM ctf_sessions WHERE id=?1)",
                [session_id],
                |row| row.get(0),
            )
            .map_err(|_| "storageUnavailable")?;
        if !exists {
            return Err("sessionNotFound");
        }
        let state = app.state::<Terminals>();
        let mut slots = state.slots.lock().map_err(|_| "terminalUnavailable")?;
        if slots.len() >= MAX_TERMINALS {
            return Err("terminalLimit");
        }
        let kind = kind.as_deref().unwrap_or("system");
        let mut command = shell(kind)?;
        if let Some(cwd) = cwd.as_ref().filter(|s| !s.is_empty()) {
            if cwd.len() > 4096 || cwd.contains(['\0', '\r', '\n']) {
                return Err("invalidDirectory");
            }
            if kind.starts_with("wsl:") {
                command.args(["--cd", cwd]);
            } else {
                let path = std::path::Path::new(cwd);
                if !path.is_absolute() || !path.is_dir() {
                    return Err("invalidDirectory");
                }
                command.cwd(path);
            }
        }
        crate::environments::terminal_variables(&app, &mut command, kind.starts_with("wsl:"))
            .map_err(|_| "invalidEnvironmentVariables")?;
        let terminal = create_process_command(command)?;
        let id = state.next.fetch_add(1, Ordering::Relaxed) + 1;
        slots.insert(id, terminal);
        Ok(id)
    })
    .await
    .map_err(|_| "terminalUnavailable")?
}

#[tauri::command]
pub fn terminal_write(
    state: State<'_, Terminals>,
    id: u64,
    data: Vec<u8>,
) -> Result<(), &'static str> {
    if data.len() > 8192 {
        return Err("terminalInputTooLarge");
    }
    let slots = state.slots.lock().map_err(|_| "terminalUnavailable")?;
    let terminal = slots.get(&id).ok_or("terminalNotFound")?;
    terminal.input.try_send(data).map_err(|error| match error {
        TrySendError::Full(_) => "terminalBusy",
        TrySendError::Disconnected(_) => "terminalClosed",
    })
}

#[tauri::command]
pub fn terminal_read(state: State<'_, Terminals>, id: u64) -> Result<TerminalOutput, &'static str> {
    let mut slots = state.slots.lock().map_err(|_| "terminalUnavailable")?;
    let terminal = slots.get_mut(&id).ok_or("terminalNotFound")?;
    let exited = terminal
        .child
        .try_wait()
        .map_err(|_| "terminalUnavailable")?
        .is_some();
    let mut output = terminal.output.lock().map_err(|_| "terminalUnavailable")?;
    let count = output.bytes.len().min(READ_LIMIT);
    let data = output.bytes.drain(..count).collect();
    let truncated = std::mem::take(&mut output.truncated);
    Ok(TerminalOutput {
        data,
        truncated,
        exited,
    })
}

#[tauri::command]
pub fn terminal_resize(
    state: State<'_, Terminals>,
    id: u64,
    cols: u16,
    rows: u16,
) -> Result<(), &'static str> {
    if !(2..=500).contains(&cols) || !(2..=300).contains(&rows) {
        return Err("invalidTerminalSize");
    }
    let slots = state.slots.lock().map_err(|_| "terminalUnavailable")?;
    slots
        .get(&id)
        .ok_or("terminalNotFound")?
        .master
        .resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|_| "terminalUnavailable")
}

#[tauri::command]
pub async fn terminal_close(app: AppHandle, id: u64) -> Result<(), &'static str> {
    spawn_blocking(move || {
        let state = app.state::<Terminals>();
        let terminal = state
            .slots
            .lock()
            .map_err(|_| "terminalUnavailable")?
            .remove(&id);
        terminal.ok_or("terminalNotFound")?;
        Ok(())
    })
    .await
    .map_err(|_| "terminalUnavailable")?
}

#[tauri::command]
pub async fn terminal_close_all(app: AppHandle) -> Result<(), &'static str> {
    spawn_blocking(move || app.state::<Terminals>().close_all())
        .await
        .map_err(|_| "terminalUnavailable")?
}

fn default_shell() -> String {
    "system".to_owned()
}

#[tauri::command]
pub async fn execution_terminal(
    app: AppHandle,
    environment: String,
    cwd: String,
    tool: Option<String>,
    terminal: Option<String>,
) -> Result<u64, String> {
    spawn_blocking(move || {
        let _guard = app.state::<crate::install::InstallState>().acquire()?;
        let env = crate::environments::resolve(&environment)?;
        if cwd.len() > 4096 || cwd.contains(['\0', '\r', '\n']) {
            return Err("Chemin invalide".into());
        }
        let mut command = if env.id == "local" {
            shell(terminal.as_deref().unwrap_or("system"))?
        } else {
            shell(&environment)?
        };
        if !cwd.is_empty() {
            if env.id == "local" {
                let path = std::path::Path::new(&cwd);
                if !path.is_absolute() || !path.is_dir() {
                    return Err("Dossier local invalide".into());
                }
                command.cwd(path);
            } else {
                command.args(["--cd", &cwd]);
            }
        }
        if let Some(id) = tool {
            let t = crate::toolbox::get(&id)?;
            if t.gui
                && env.os == "linux"
                && !crate::environments::probe(
                    &env,
                    "/bin/sh",
                    &["-c", "test -n \"$DISPLAY$WAYLAND_DISPLAY\""],
                )
                .is_ok_and(|(c, _)| c == 0)
            {
                return Err(
                    "Cet outil nécessite une session graphique Linux / WSLg disponible".into(),
                );
            }
            let detection = crate::toolbox::detect(t, &env, false);
            let path = detection
                .path
                .ok_or("Outil non détecté dans cet environnement")?;
            let args = if t.gui {
                Vec::<String>::new()
            } else {
                vec!["--help".into()]
            };
            if env.os == "windows" {
                let script = format!(
                    "& '{}' {}",
                    path.replace('\'', "''"),
                    args.iter()
                        .map(|a| format!("'{}'", a.replace('\'', "''")))
                        .collect::<Vec<_>>()
                        .join(" ")
                );
                command = CommandBuilder::new(
                    crate::execution::find("powershell.exe").ok_or("PowerShell indisponible")?,
                );
                command.args(["-NoProfile", "-NoExit", "-Command", &script]);
                if !cwd.is_empty() {
                    command.cwd(&cwd);
                }
            } else {
                if env.id == "local" {
                    command = CommandBuilder::new("/bin/sh");
                    if !cwd.is_empty() {
                        command.cwd(&cwd);
                    }
                } else {
                    command.args(["--exec", "/bin/sh"]);
                }
                command.args(["-c", "\"$@\"; exec /bin/sh -l", "cykit", &path]);
                command.args(args);
            }
        }
        let state = app.state::<Terminals>();
        let mut slots = state.slots.lock().map_err(|_| "Terminal occupé")?;
        if slots.len() >= MAX_TERMINALS {
            return Err("Limite de huit terminaux".into());
        }
        crate::environments::terminal_variables(&app, &mut command, env.id.starts_with("wsl:"))?;
        let terminal = create_process_command(command)?;
        let id = state.next.fetch_add(1, Ordering::Relaxed) + 1;
        slots.insert(id, terminal);
        Ok(id)
    })
    .await
    .map_err(|_| "Terminal indisponible".to_owned())?
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LayoutEntry {
    #[serde(default = "default_shell")]
    kind: String,
    #[serde(default)]
    cwd: String,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
}

#[tauri::command]
pub async fn terminal_layout_load(
    app: AppHandle,
    session_id: i64,
) -> Result<Vec<LayoutEntry>, &'static str> {
    if session_id < 1 {
        return Err("invalidSession");
    }
    spawn_blocking(move || {
        let db = open(&database_path(&app)?).map_err(|_| "storageUnavailable")?;
        let mut query = db.prepare("SELECT x,y,width,height,kind,cwd FROM terminal_layouts WHERE session_id=?1 ORDER BY position")
            .map_err(|_| "storageUnavailable")?;
        let rows = query.query_map([session_id], |row| Ok(LayoutEntry {
            x: row.get(0)?, y: row.get(1)?, width: row.get(2)?, height: row.get(3)?, kind: row.get(4)?, cwd: row.get(5)?
        })).map_err(|_| "storageUnavailable")?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|_| "storageUnavailable")
    }).await.map_err(|_| "storageUnavailable")?
}

#[tauri::command]
pub async fn terminal_layout_save(
    app: AppHandle,
    session_id: i64,
    entries: Vec<LayoutEntry>,
) -> Result<(), &'static str> {
    if session_id < 1
        || entries.len() > MAX_TERMINALS
        || entries.iter().any(|entry| {
            !(matches!(entry.kind.as_str(), "system" | "powershell" | "cmd")
                || entry.kind.starts_with("wsl:"))
                || entry.kind.len() > 256
                || entry.cwd.len() > 4096
                || entry.cwd.contains(['\0', '\r', '\n'])
                || entry.x > 16000
                || entry.y > 16000
                || !(220..=2000).contains(&entry.width)
                || !(150..=1200).contains(&entry.height)
        })
    {
        return Err("invalidTerminalLayout");
    }
    spawn_blocking(move || {
        let mut db = open(&database_path(&app)?).map_err(|_| "storageUnavailable")?;
        let tx = db.transaction().map_err(|_| "storageUnavailable")?;
        let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM ctf_sessions WHERE id=?1)", [session_id], |row| row.get(0))
            .map_err(|_| "storageUnavailable")?;
        if !exists { return Err("sessionNotFound"); }
        tx.execute("DELETE FROM terminal_layouts WHERE session_id=?1", [session_id]).map_err(|_| "storageUnavailable")?;
        for (index, entry) in entries.iter().enumerate() {
            tx.execute("INSERT INTO terminal_layouts(session_id,position,x,y,width,height,kind,cwd) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                rusqlite::params![session_id,index as i64,entry.x,entry.y,entry.width,entry.height,entry.kind,entry.cwd])
                .map_err(|_| "storageUnavailable")?;
        }
        tx.commit().map_err(|_| "storageUnavailable")
    }).await.map_err(|_| "storageUnavailable")?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn independent_terminals_execute_and_close() {
        let first = create_process("system").expect("first PTY");
        #[cfg(windows)]
        let second = create_process("cmd").expect("CMD PTY");
        #[cfg(unix)]
        let second = create_process("system").expect("second PTY");
        assert_ne!(first.child.process_id(), second.child.process_id());
        first.input.send(b"\x1b[1;1R".to_vec()).unwrap();
        second.input.send(b"\x1b[1;1R".to_vec()).unwrap();
        first
            .input
            .send(b"echo Cykit_FIRST_ONLY\r\n".to_vec())
            .unwrap();
        second
            .input
            .send(b"echo Cykit_SECOND_ONLY\r\n".to_vec())
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            let first_output: Vec<u8> =
                first.output.lock().unwrap().bytes.iter().copied().collect();
            let second_output: Vec<u8> = second
                .output
                .lock()
                .unwrap()
                .bytes
                .iter()
                .copied()
                .collect();
            if first_output
                .windows(b"Cykit_FIRST_ONLY".len())
                .any(|s| s == b"Cykit_FIRST_ONLY")
                && second_output
                    .windows(b"Cykit_SECOND_ONLY".len())
                    .any(|s| s == b"Cykit_SECOND_ONLY")
            {
                assert!(!first_output
                    .windows(b"Cykit_SECOND_ONLY".len())
                    .any(|s| s == b"Cykit_SECOND_ONLY"));
                assert!(!second_output
                    .windows(b"Cykit_FIRST_ONLY".len())
                    .any(|s| s == b"Cykit_FIRST_ONLY"));
                break;
            }
            assert!(Instant::now() < deadline, "PTY output timed out: first bytes {}, second bytes {}, first marker {}, second marker {}", first_output.len(), second_output.len(), first_output.windows(b"Cykit_FIRST_ONLY".len()).any(|s| s == b"Cykit_FIRST_ONLY"), second_output.windows(b"Cykit_SECOND_ONLY".len()).any(|s| s == b"Cykit_SECOND_ONLY"));
            std::thread::sleep(Duration::from_millis(50));
        }
        #[cfg(windows)]
        let descendant = {
            use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE};
            first
                .input
                .send(b"powershell.exe -NoProfile -Command Start-Sleep -Seconds 120\r\n".to_vec())
                .unwrap();
            let shell_pid = first.child.process_id().unwrap();
            let powershell = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
                .join("System32")
                .join("WindowsPowerShell")
                .join("v1.0")
                .join("powershell.exe");
            let deadline = Instant::now() + Duration::from_secs(15);
            loop {
                let script = format!("Get-CimInstance Win32_Process -Filter 'ParentProcessId = {shell_pid}' | Select-Object -ExpandProperty ProcessId");
                let output = std::process::Command::new(&powershell)
                    .args(["-NoProfile", "-Command", &script])
                    .output()
                    .unwrap();
                if let Some(pid) = String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .find_map(|line| line.trim().parse::<u32>().ok())
                {
                    let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
                    if !handle.is_null() {
                        break handle;
                    }
                }
                assert!(Instant::now() < deadline, "descendant process not observed");
                std::thread::sleep(Duration::from_millis(200));
            }
        };
        first
            .master
            .resize(PtySize {
                rows: 35,
                cols: 120,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        assert_eq!(first.master.get_size().unwrap().cols, 120);
        #[cfg(windows)]
        let process = unsafe {
            use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE};
            OpenProcess(PROCESS_SYNCHRONIZE, 0, first.child.process_id().unwrap())
        };
        drop(first);
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
            use windows_sys::Win32::System::Threading::WaitForSingleObject;
            assert!(!process.is_null());
            assert_eq!(WaitForSingleObject(process, 5000), WAIT_OBJECT_0);
            CloseHandle(process);
            assert_eq!(WaitForSingleObject(descendant, 5000), WAIT_OBJECT_0);
            CloseHandle(descendant);
        }
        drop(second);
    }
}
