use serde::Serialize;
use std::{
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use tauri::{async_runtime::spawn_blocking, State};

#[derive(Default)]
pub struct InstallState(Arc<AtomicBool>);
impl InstallState {
    pub fn acquire(&self) -> Result<BusyGuard, &'static str> {
        self.0
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| "installationBusy")?;
        Ok(BusyGuard(self.0.clone()))
    }
    pub fn busy(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

pub struct BusyGuard(Arc<AtomicBool>);
impl Drop for BusyGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallPlan {
    supported: bool,
    command: &'static str,
    license_url: &'static str,
    source_terms: &'static str,
}

fn validate(id: &str) -> Result<(), &'static str> {
    if id != "wireshark" {
        return Err("installationUnsupported");
    }
    if !cfg!(windows) {
        return Err("installationUnsupported");
    }
    Ok(())
}

#[tauri::command]
pub fn tool_install_plan(id: String) -> Result<InstallPlan, &'static str> {
    validate(&id)?;
    let _ = winget()?;
    Ok(InstallPlan {
        supported: cfg!(windows),
        command: "winget install --id WiresharkFoundation.Wireshark --exact --source winget --interactive --disable-interactivity --accept-package-agreements --accept-source-agreements --no-upgrade",
        license_url: "https://gitlab.com/wireshark/wireshark/-/blob/HEAD/COPYING",
        source_terms: "https://learn.microsoft.com/en-us/windows/package-manager/winget/install#license-agreements",
    })
}

fn run(command: &mut Command, timeout: Duration) -> Result<i32, &'static str> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // Hide the launcher; the requested installer remains interactive.
    }
    let mut child = command.spawn().map_err(|_| "packageManagerUnavailable")?;
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.code().unwrap_or(-1)),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(100)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                // Native installer services may outlive WinGet. No rollback is claimed.
                return Err("installationWaitExpired");
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("installationStatusUnavailable");
            }
        }
    }
}

fn winget() -> Result<Command, &'static str> {
    #[cfg(windows)]
    {
        let path = std::env::var_os("LOCALAPPDATA")
            .map(std::path::PathBuf::from)
            .ok_or("packageManagerUnavailable")?
            .join("Microsoft/WindowsApps/winget.exe");
        if !path.is_file() {
            return Err("packageManagerUnavailable");
        }
        Ok(Command::new(path))
    }
    #[cfg(not(windows))]
    {
        Err("installationUnsupported")
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallResult {
    exit_code: i32,
    verified: bool,
}

#[tauri::command]
pub async fn tool_install(
    id: String,
    accepted: bool,
    state: State<'_, InstallState>,
) -> Result<InstallResult, &'static str> {
    validate(&id)?;
    if !accepted {
        return Err("installationNotConfirmed");
    }
    state
        .0
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .map_err(|_| "installationBusy")?;
    let guard = BusyGuard(state.0.clone());
    spawn_blocking(move || {
        let _guard = guard;
        let mut command = winget()?;
        command.args([
            "install",
            "--id",
            "WiresharkFoundation.Wireshark",
            "--exact",
            "--source",
            "winget",
            "--interactive",
            "--disable-interactivity",
            "--accept-package-agreements",
            "--accept-source-agreements",
            "--no-upgrade",
        ]);
        let exit_code = run(&mut command, Duration::from_secs(900))?;
        let mut check = winget()?;
        check.args([
            "list",
            "--id",
            "WiresharkFoundation.Wireshark",
            "--exact",
            "--source",
            "winget",
            "--disable-interactivity",
        ]);
        let verified = run(&mut check, Duration::from_secs(30)).is_ok_and(|code| code == 0);
        Ok(InstallResult {
            exit_code,
            verified,
        })
    })
    .await
    .map_err(|_| "installationStatusUnavailable")?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arbitrary_packages_and_commands_are_rejected() {
        assert!(validate("wireshark; whoami").is_err());
        assert!(validate("../winget.exe").is_err());
        assert!(validate("unknown").is_err());
    }
    #[test]
    fn runner_reports_failure_and_stops_waiting_for_a_hung_process() {
        #[cfg(windows)]
        let program = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
            .join("System32/WindowsPowerShell/v1.0/powershell.exe");
        #[cfg(unix)]
        let program = std::path::PathBuf::from("/bin/sh");
        let mut failure = Command::new(&program);
        #[cfg(windows)]
        failure.args(["-NoProfile", "-Command", "exit 7"]);
        #[cfg(unix)]
        failure.args(["-c", "exit 7"]);
        assert_eq!(run(&mut failure, Duration::from_secs(10)).unwrap(), 7);
        let mut hanging = Command::new(program);
        #[cfg(windows)]
        hanging.args(["-NoProfile", "-Command", "Start-Sleep -Seconds 30"]);
        #[cfg(unix)]
        hanging.args(["-c", "read value"]);
        #[cfg(windows)]
        assert_eq!(
            run(&mut hanging, Duration::from_millis(300)).unwrap_err(),
            "installationWaitExpired"
        );
        #[cfg(unix)]
        assert!(run(&mut hanging, Duration::from_millis(300)).is_ok());
    }
}
