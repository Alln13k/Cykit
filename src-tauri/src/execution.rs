use std::{
    io::Read,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub fn text(bytes: &[u8]) -> String {
    if bytes.contains(&0) {
        String::from_utf16_lossy(
            &bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|p| u16::from_le_bytes([p[0], p[1]]))
                .collect::<Vec<_>>(),
        )
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

pub fn output(mut command: Command, seconds: u64) -> Result<(i32, String), String> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = command
        .spawn()
        .map_err(|_| "Commande indisponible".to_owned())?;
    let stdout = child.stdout.take().ok_or("Sortie indisponible")?;
    let stderr = child.stderr.take().ok_or("Sortie indisponible")?;
    let read = |reader: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut data = Vec::new();
            let mut reader = reader;
            let mut buf = [0; 4096];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let keep = n.min(131072usize.saturating_sub(data.len()));
                data.extend_from_slice(&buf[..keep]);
            }
            data
        })
    };
    let out = read(Box::new(stdout));
    let err = read(Box::new(stderr));
    let deadline = Instant::now() + Duration::from_secs(seconds);
    loop {
        match child.try_wait().map_err(|_| "Processus indisponible")? {
            Some(status) => {
                let stdout = text(&out.join().unwrap_or_default());
                let stderr = text(&err.join().unwrap_or_default());
                return Ok((status.code().unwrap_or(-1), stdout + &stderr));
            }
            None if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            None => {
                child.kill().ok();
                child.wait().ok();
                return Err("Délai de commande dépassé".into());
            }
        }
    }
}

pub fn find(program: &str) -> Option<std::path::PathBuf> {
    if program.contains(['/', '\\']) {
        let path = std::path::PathBuf::from(program);
        return path.is_absolute().then_some(path).filter(|p| p.is_file());
    }
    let suffixes = if cfg!(windows) {
        vec![".exe", ".cmd", ".bat", ".ps1", ""]
    } else {
        vec![""]
    };
    std::env::split_paths(&std::env::var_os("PATH")?)
        .flat_map(|dir| {
            suffixes
                .iter()
                .map(move |suffix| dir.join(format!("{program}{suffix}")))
        })
        .find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_utf16_output() {
        assert_eq!(text(&[75, 0, 97, 0, 108, 0, 105, 0]), "Kali");
    }
    #[test]
    fn commands_report_failure_and_timeout() {
        let mut failed = if cfg!(windows) {
            Command::new("cmd.exe")
        } else {
            Command::new("/bin/sh")
        };
        if cfg!(windows) {
            failed.args(["/d", "/c", "exit 7"]);
        } else {
            failed.args(["-c", "exit 7"]);
        }
        assert_eq!(output(failed, 5).unwrap().0, 7);
        let mut timed = if cfg!(windows) {
            Command::new("powershell.exe")
        } else {
            Command::new("/bin/sh")
        };
        if cfg!(windows) {
            timed.args(["-NoProfile", "-Command", "Start-Sleep -Seconds 5"]);
        } else {
            timed.args(["-c", "sleep 5"]);
        }
        let begin = Instant::now();
        assert!(output(timed, 1).unwrap_err().contains("Délai"));
        assert!(begin.elapsed() < Duration::from_secs(4));
    }
}
