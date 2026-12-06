use crate::execution::{find, output};
use serde::{Deserialize, Serialize};
use std::process::Command;
use tauri::{async_runtime::spawn_blocking, AppHandle};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Environment {
    pub id: String,
    pub name: String,
    pub os: String,
    pub version: Option<u8>,
    pub running: bool,
    pub default: bool,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inventory {
    pub environments: Vec<Environment>,
    pub wsl_available: bool,
    pub status: String,
    pub prerequisites: String,
}

pub fn wsl_path() -> Result<std::path::PathBuf, String> {
    let path =
        std::path::PathBuf::from(std::env::var_os("SystemRoot").ok_or("WSL nécessite Windows")?)
            .join("System32/wsl.exe");
    if path.is_file() {
        Ok(path)
    } else {
        Err("WSL indisponible".into())
    }
}
pub fn distributions(text: &str) -> Vec<Environment> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            let default = line.starts_with('*');
            let columns: Vec<_> = line
                .trim_start_matches('*')
                .split("  ")
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            let parts: Vec<_> = if columns.len() == 3 {
                columns
            } else {
                line.trim_start_matches('*').split_whitespace().collect()
            };
            let version = parts
                .last()?
                .parse::<u8>()
                .ok()
                .filter(|v| matches!(v, 1 | 2))?;
            if parts.len() < 3 {
                return None;
            }
            let name = parts[..parts.len() - 2].join(" ");
            Some(Environment {
                id: format!("wsl:{name}"),
                name,
                os: "linux".into(),
                version: Some(version),
                running: matches!(
                    parts[parts.len() - 2],
                    "Running" | "En cours d’exécution" | "En cours d'exécution"
                ),
                default,
            })
        })
        .collect()
}
pub fn inventory() -> Inventory {
    let mut environments = vec![Environment {
        id: "local".into(),
        name: if cfg!(windows) {
            "Windows"
        } else {
            "Linux local"
        }
        .into(),
        os: if cfg!(windows) { "windows" } else { "linux" }.into(),
        version: None,
        running: true,
        default: !cfg!(windows),
    }];
    let mut status = String::new();
    let mut wsl_available = false;
    if let Ok(path) = wsl_path() {
        let mut c = Command::new(&path);
        c.args(["--list", "--verbose"]);
        if let Ok((code, text)) = output(c, 10) {
            if code == 0 {
                environments.extend(distributions(&text));
                wsl_available = true;
            } else {
                status = text;
            }
        }
        let mut c = Command::new(&path);
        c.arg("--status");
        if let Ok((_, s)) = output(c, 8) {
            status.push_str(&s);
        }
        let mut c = Command::new(path);
        c.arg("--version");
        if let Ok((_, s)) = output(c, 8) {
            status.push_str(&s);
        }
    }
    let prerequisites = if cfg!(windows) {
        let script="[Console]::OutputEncoding=[Text.UTF8Encoding]::new(); Get-CimInstance Win32_OperatingSystem | Select-Object Caption,BuildNumber | Format-List; Get-CimInstance Win32_Processor | Select-Object VirtualizationFirmwareEnabled,SecondLevelAddressTranslationExtensions | Format-List; 'Fonctionnalités WSL/VirtualMachinePlatform (peuvent nécessiter les droits administrateur)'; 'Microsoft-Windows-Subsystem-Linux','VirtualMachinePlatform' | ForEach-Object { Get-WindowsOptionalFeature -Online -FeatureName $_ -ErrorAction Continue | Select-Object FeatureName,State | Format-List }";
        let mut c = Command::new("powershell.exe");
        c.args(["-NoProfile", "-NonInteractive", "-Command", script]);
        output(c, 15).map(|(_, s)| s).unwrap_or_else(|e| e)
    } else {
        "WSL est propre à Windows. Les outils Linux s’exécutent directement dans l’environnement local.".into()
    };
    Inventory {
        environments,
        wsl_available,
        status,
        prerequisites,
    }
}
pub fn resolve(id: &str) -> Result<Environment, String> {
    if id == "local" {
        return Ok(Environment {
            id: "local".into(),
            name: if cfg!(windows) {
                "Windows"
            } else {
                "Linux local"
            }
            .into(),
            os: if cfg!(windows) { "windows" } else { "linux" }.into(),
            version: None,
            running: true,
            default: true,
        });
    }
    let mut c = Command::new(wsl_path()?);
    c.args(["--list", "--verbose"]);
    let (code, text) = output(c, 10)?;
    if code != 0 {
        return Err(text);
    }
    distributions(&text)
        .into_iter()
        .find(|e| e.id == id)
        .ok_or("Environnement introuvable".into())
}
pub fn command(env: &Environment, program: &str, args: &[String]) -> Result<Command, String> {
    if env.id == "local" {
        let path = find(program).ok_or_else(|| format!("Commande absente : {program}"))?;
        let mut c = if cfg!(windows)
            && path
                .extension()
                .is_some_and(|s| s == "cmd" || s == "bat" || s == "ps1")
        {
            let mut c = Command::new(find("powershell.exe").ok_or("PowerShell absent")?);
            let quote = |s: &str| format!("'{}'", s.replace('\'', "''"));
            c.args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                &format!(
                    "& {} {}; exit $LASTEXITCODE",
                    quote(&path.to_string_lossy()),
                    args.iter().map(|s| quote(s)).collect::<Vec<_>>().join(" ")
                ),
            ]);
            c
        } else {
            let mut c = Command::new(path);
            c.args(args);
            c
        };
        c.env("LC_ALL", "C");
        Ok(c)
    } else {
        let mut c = Command::new(wsl_path()?);
        c.args([
            "--distribution",
            &env.name,
            "--exec",
            "/usr/bin/env",
            "LC_ALL=C",
            program,
        ]);
        c.args(args);
        Ok(c)
    }
}
pub fn probe(env: &Environment, program: &str, args: &[&str]) -> Result<(i32, String), String> {
    output(
        command(
            env,
            program,
            &args.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        )?,
        10,
    )
}
pub fn available(env: &Environment, program: &str) -> bool {
    if env.id == "local" && cfg!(windows) {
        find(program).is_some()
    } else {
        probe(
            env,
            "/bin/sh",
            &["-c", "command -v -- \"$1\"", "cykit", program],
        )
        .is_ok_and(|(c, _)| c == 0)
    }
}
#[tauri::command]
pub async fn environment_inventory() -> Result<Inventory, String> {
    spawn_blocking(|| Ok(inventory()))
        .await
        .map_err(|_| "Détection indisponible".to_owned())?
}
#[tauri::command]
pub async fn environment_info(id: String) -> Result<String, String> {
    spawn_blocking(move||{let env=resolve(&id)?;if env.os=="windows"{return Ok(inventory().prerequisites);}let (_,s)=probe(&env,"/bin/sh",&["-c","uname -a; cat /etc/os-release; id; free -h; df -h /; command -v apt-get pipx cargo git sudo; if command -v apt >/dev/null; then apt list --upgradable; fi"])?;Ok(s)}).await.map_err(|_|"Diagnostic indisponible".to_owned())?
}
#[tauri::command]
pub async fn environment_files(id: String) -> Result<(), String> {
    spawn_blocking(move || {
        let env = resolve(&id)?;
        if env.id == "local" {
            return Err("Choisir une distribution WSL".into());
        }
        open::that_detached(format!("\\\\wsl.localhost\\{}", env.name))
            .map_err(|_| "Explorateur indisponible".into())
    })
    .await
    .map_err(|_| "Explorateur indisponible".to_owned())?
}
#[tauri::command]
pub async fn environment_path(id: String, path: String) -> Result<String, String> {
    spawn_blocking(move || {
        if path.len() > 4096 || path.contains(['\0', '\r', '\n']) {
            return Err("Chemin invalide".into());
        }
        let env = resolve(&id)?;
        if env.id == "local" {
            return Ok(path);
        }
        let (code, value) = probe(&env, "wslpath", &["-u", &path])?;
        if code != 0 {
            return Err(value);
        }
        Ok(value.trim().into())
    })
    .await
    .map_err(|_| "Conversion indisponible".to_owned())?
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    pub environment: String,
    pub terminal: String,
    pub cwd: String,
    pub manager: String,
    pub density: String,
    #[serde(default)]
    pub variables: std::collections::BTreeMap<String, String>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            environment: "local".into(),
            terminal: "system".into(),
            cwd: String::new(),
            manager: "auto".into(),
            density: "normal".into(),
            variables: Default::default(),
        }
    }
}
impl Settings {
    fn validate(&self) -> Result<(), String> {
        if !matches!(self.terminal.as_str(), "system" | "powershell" | "cmd")
            || !matches!(
                self.manager.as_str(),
                "auto" | "winget" | "apt" | "pipx" | "cargo" | "git" | "scoop" | "choco"
            )
            || !matches!(self.density.as_str(), "compact" | "normal")
            || self.cwd.len() > 4096
            || self.cwd.contains(['\0', '\r', '\n'])
            || self.variables.len() > 32
            || self.variables.iter().any(|(key, value)| {
                key.is_empty()
                    || key.len() > 64
                    || !key.bytes().enumerate().all(|(i, c)| {
                        c == b'_' || c.is_ascii_alphabetic() || (i > 0 && c.is_ascii_digit())
                    })
                    || key.eq_ignore_ascii_case("WSLENV")
                    || value.len() > 4096
                    || value.contains(['\0', '\r', '\n'])
            })
        {
            return Err("Préférences ou variables invalides".into());
        }
        Ok(())
    }
}
pub fn read_settings(db: &rusqlite::Connection) -> Result<Settings, String> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS execution_settings(id INTEGER PRIMARY KEY CHECK(id=1), value TEXT NOT NULL)").map_err(|e|e.to_string())?;
    let raw: Result<String, _> =
        db.query_row("SELECT value FROM execution_settings WHERE id=1", [], |r| {
            r.get(0)
        });
    match raw {
        Ok(value) => {
            let settings: Settings =
                serde_json::from_str(&value).map_err(|_| "Préférences d’exécution corrompues")?;
            settings.validate()?;
            Ok(settings)
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(Settings::default()),
        Err(e) => Err(e.to_string()),
    }
}
pub fn terminal_variables(
    app: &AppHandle,
    command: &mut portable_pty::CommandBuilder,
    wsl: bool,
) -> Result<(), String> {
    let db = crate::preferences::open(&crate::preferences::database_path(app)?)
        .map_err(|e| e.to_string())?;
    let settings = read_settings(&db)?;
    for (key, value) in &settings.variables {
        command.env(key, value);
    }
    if wsl && !settings.variables.is_empty() {
        let mut names: Vec<_> = settings
            .variables
            .keys()
            .map(|k| format!("{k}/u"))
            .collect();
        if let Ok(existing) = std::env::var("WSLENV") {
            names.push(existing);
        }
        command.env("WSLENV", names.join(":"));
    }
    Ok(())
}
#[tauri::command]
pub async fn environment_settings(
    app: AppHandle,
    settings: Option<Settings>,
) -> Result<Settings, String> {
    spawn_blocking(move || {
        let db = crate::preferences::open(&crate::preferences::database_path(&app)?)
            .map_err(|e| e.to_string())?;
        read_settings(&db)?;
        if let Some(settings) = settings {
            settings.validate()?;
            resolve(&settings.environment)?;
            db.execute(
                "INSERT INTO execution_settings VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET value=excluded.value",
                [serde_json::to_string(&settings).map_err(|e|e.to_string())?],
            ).map_err(|e|e.to_string())?;
        }
        read_settings(&db)
    }).await.map_err(|_| "Réglages indisponibles".to_owned())?
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_distros() {
        let v = distributions(" NAME STATE VERSION\n* kali-linux Running 2\n Ubuntu Stopped 1");
        assert_eq!(v.len(), 2);
        assert!(v[0].default);
        assert_eq!(v[1].version, Some(1));
    }
    #[test]
    fn localized_names_and_states() {
        let v = distributions("  NOM                   ÉTAT                      VERSION\n* Mon Ubuntu            En cours d’exécution       2\n  kali-linux            Arrêté                     2\nInvalid row");
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].name, "Mon Ubuntu");
        assert!(v[0].running && v[0].default);
        assert!(!v[1].running);
    }
    #[test]
    fn execution_settings_validate_and_roundtrip() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        let mut settings = read_settings(&db).unwrap();
        settings.manager = "git".into();
        settings
            .variables
            .insert("CTF_WORKSPACE".into(), "/home/student/a space".into());
        assert!(settings.validate().is_ok());
        db.execute(
            "INSERT INTO execution_settings VALUES(1,?1)",
            [serde_json::to_string(&settings).unwrap()],
        )
        .unwrap();
        assert_eq!(read_settings(&db).unwrap().variables, settings.variables);
        settings.variables.insert("X;exec".into(), "bad".into());
        assert!(settings.validate().is_err());
        settings.variables.remove("X;exec");
        settings.cwd = "/tmp\ncommand".into();
        assert!(settings.validate().is_err());
    }
}
