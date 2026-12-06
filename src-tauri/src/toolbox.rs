use crate::environments::{available, probe, resolve, Environment};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use tauri::{async_runtime::spawn_blocking, AppHandle};
#[derive(Clone, Deserialize, Serialize)]
pub struct Tool {
    pub id: String,
    pub name: String,
    pub category: String,
    pub binary: String,
    pub apt: String,
    pub winget: String,
    pub url: String,
    pub documentation: String,
    pub description: String,
    pub example: String,
    pub gui: bool,
    pub systems: Vec<String>,
    pub requirements: Vec<String>,
    pub methods: Vec<String>,
}
pub fn registry() -> &'static [Tool] {
    static TOOLS: OnceLock<Vec<Tool>> = OnceLock::new();
    TOOLS.get_or_init(|| {
        serde_json::from_str(include_str!("../resources/tools.json"))
            .expect("catalogue embarqué invalide")
    })
}
pub fn get(id: &str) -> Result<&'static Tool, String> {
    registry()
        .iter()
        .find(|t| t.id == id)
        .ok_or("Outil inconnu".into())
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Detection {
    pub id: String,
    pub installed: Option<bool>,
    pub path: Option<String>,
    pub version: Option<String>,
    pub error: Option<String>,
}
pub fn detect(tool: &Tool, env: &Environment, version: bool) -> Detection {
    let mut value = Detection {
        id: tool.id.clone(),
        installed: None,
        path: None,
        version: None,
        error: None,
    };
    if tool.binary.is_empty() {
        value.error = Some("Application web : aucune présence locale présumée".into());
        return value;
    }
    if tool.id == "wsl" && env.os == "windows" {
        let inv = crate::environments::inventory();
        value.installed = Some(inv.wsl_available);
        value.path = crate::environments::wsl_path()
            .ok()
            .map(|p| p.to_string_lossy().into());
        if version {
            value.version = Some(inv.status);
        }
        return value;
    }
    if env.os == "windows" {
        value.path = crate::execution::find(&tool.binary).map(|p| p.to_string_lossy().to_string());
        if tool.id == "python3" {
            if value
                .path
                .as_ref()
                .is_some_and(|p| p.to_lowercase().contains("\\microsoft\\windowsapps\\"))
            {
                value.path = None;
            }
            if value.path.is_none() {
                for base in ["LOCALAPPDATA", "ProgramFiles"] {
                    if let Some(root) = std::env::var_os(base) {
                        for version in ["315", "314", "313", "312", "311", "310"] {
                            let relative = if base == "LOCALAPPDATA" {
                                format!("Programs/Python/Python{version}/python.exe")
                            } else {
                                format!("Python{version}/python.exe")
                            };
                            let path = std::path::PathBuf::from(&root).join(relative);
                            if path.is_file() {
                                value.path = Some(path.to_string_lossy().into());
                                break;
                            }
                        }
                    }
                }
            }
        }
        if value.path.is_none() {
            let relative = match tool.id.as_str() {
                "wireshark" => Some("Wireshark/Wireshark.exe"),
                "tshark" => Some("Wireshark/tshark.exe"),
                "nmap" => Some("Nmap/nmap.exe"),
                "ncat" => Some("Nmap/ncat.exe"),
                "powershell" => Some("PowerShell/7/pwsh.exe"),
                "git" => Some("Git/cmd/git.exe"),
                _ => None,
            };
            if let Some(relative) = relative {
                for base in ["ProgramFiles", "ProgramFiles(x86)"] {
                    if let Some(root) = std::env::var_os(base) {
                        let p = std::path::PathBuf::from(root).join(relative);
                        if p.is_file() {
                            value.path = Some(p.to_string_lossy().into());
                        }
                    }
                }
            }
        }
        value.installed = Some(value.path.is_some());
    } else {
        match probe(
            env,
            "/bin/sh",
            &["-c", "command -v -- \"$1\" || { for dir in \"$HOME/.local/bin\" \"$HOME/.cargo/bin\"; do if [ -x \"$dir/$1\" ]; then printf '%s\\n' \"$dir/$1\"; exit 0; fi; done; exit 1; }", "cykit", &tool.binary],
        ) {
            Ok((0, path)) => {
                value.installed = Some(true);
                value.path = Some(path.trim().into());
            }
            Ok(_) => value.installed = Some(false),
            Err(e) => value.error = Some(e),
        }
        if version && value.installed == Some(true) && !tool.apt.is_empty() {
            if let Ok((0, v)) = probe(env, "dpkg-query", &["-W", "-f=${Version}", &tool.apt]) {
                value.version = Some(v.trim().into());
            }
        }
    }
    if version
        && value.installed == Some(true)
        && value.version.is_none()
        && !tool.gui
        && (env.os != "windows"
            || matches!(
                tool.id.as_str(),
                "nmap"
                    | "tshark"
                    | "ncat"
                    | "git"
                    | "python3"
                    | "powershell"
                    | "windows-powershell"
            ))
    {
        let args = if matches!(tool.id.as_str(), "powershell" | "windows-powershell") {
            vec![
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "$PSVersionTable.PSVersion.ToString()",
            ]
        } else {
            vec!["--version"]
        };
        if let Ok((0, v)) = probe(env, value.path.as_deref().unwrap_or(&tool.binary), &args) {
            value.version = v
                .lines()
                .find(|s| s.chars().any(|c| c.is_ascii_digit()))
                .map(|s| s.chars().take(250).collect());
        }
    }
    if version && env.os == "windows" && value.installed == Some(true) && value.version.is_none() {
        if let Some(path) = value.path.as_deref() {
            let script=format!("[Console]::OutputEncoding=[Text.UTF8Encoding]::new(); (Get-Item -LiteralPath '{}').VersionInfo.ProductVersion",path.replace('\'',"''"));
            if let Ok((0, v)) = probe(
                env,
                "powershell.exe",
                &["-NoProfile", "-NonInteractive", "-Command", &script],
            ) {
                if !v.trim().is_empty() {
                    value.version = Some(v.trim().chars().take(250).collect());
                }
            }
        }
    }
    value
}
#[tauri::command]
pub fn toolbox_catalog() -> Vec<Tool> {
    registry().to_vec()
}
#[tauri::command]
pub async fn toolbox_detect(
    environment: String,
    id: Option<String>,
) -> Result<Vec<Detection>, String> {
    spawn_blocking(move || {
        let env = resolve(&environment)?;
        if let Some(id) = id {
            Ok(vec![detect(get(&id)?, &env, true)])
        } else if env.os == "linux" {
            let script = "for name do path=$(command -v -- \"$name\" 2>/dev/null); if [ -z \"$path\" ]; then for dir in \"$HOME/.local/bin\" \"$HOME/.cargo/bin\"; do if [ -x \"$dir/$name\" ]; then path=\"$dir/$name\"; break; fi; done; fi; printf '%s\\t%s\\n' \"$name\" \"$path\"; done";
            let mut args = vec!["-c",script,"cykit"];
            args.extend(registry().iter().filter(|t|!t.binary.is_empty()).map(|t|t.binary.as_str()));
            let result = probe(&env,"/bin/sh",&args);
            Ok(registry().iter().map(|t| {
                let path = result.as_ref().ok().filter(|(c,_)|*c==0).and_then(|(_,s)|s.lines().find_map(|line|line.split_once('\t').filter(|(name,_)|*name==t.binary).map(|(_,path)|path.to_owned()))).filter(|s|!s.is_empty());
                Detection { id:t.id.clone(), installed: if t.binary.is_empty() || !result.as_ref().is_ok_and(|(c,_)|*c==0) {None} else {Some(path.is_some())},path,version:None,error:result.as_ref().err().cloned() }
            }).collect())
        } else {
            Ok(registry().iter().map(|t| detect(t, &env, false)).collect())
        }
    })
    .await
    .map_err(|_| "Détection indisponible".to_owned())?
}
#[tauri::command]
pub async fn toolbox_link(id: String, documentation: bool) -> Result<(), String> {
    let t = get(&id)?;
    let url = if documentation {
        t.documentation.clone()
    } else {
        t.url.clone()
    };
    spawn_blocking(move || open::that_detached(url).map_err(|_| "Navigateur indisponible".into()))
        .await
        .map_err(|_| "Navigateur indisponible".to_owned())?
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub tool: String,
    pub environment: String,
    pub action: String,
    pub manager: String,
    pub program: String,
    pub args: Vec<String>,
    pub privileged: bool,
    pub dependencies: Vec<String>,
    pub explanation: String,
}
pub fn plan(id: &str, environment: &str, action: &str, manager: &str) -> Result<Plan, String> {
    if !matches!(action, "install" | "uninstall") {
        return Err("Action inconnue".into());
    }
    let t = get(id)?;
    let env = resolve(environment)?;
    let manager = if manager == "auto" {
        if env.os == "windows" {
            "winget"
        } else {
            "apt"
        }
    } else {
        manager
    };
    let mut p = Plan {
        tool: id.into(),
        environment: environment.into(),
        action: action.into(),
        manager: manager.into(),
        program: String::new(),
        args: vec![],
        privileged: false,
        dependencies: vec![],
        explanation: String::new(),
    };
    match manager {
        "winget" if env.os == "windows" && !t.winget.is_empty() => {
            if !available(&env, "winget") {
                return Err("WinGet est absent".into());
            }
            let (c, text) = probe(
                &env,
                "winget",
                &[
                    "show",
                    "--id",
                    &t.winget,
                    "--exact",
                    "--source",
                    "winget",
                    "--disable-interactivity",
                ],
            )?;
            if c != 0 {
                return Err(format!("Paquet WinGet indisponible : {text}"));
            }
            p.program = "winget".into();
            p.args = vec![
                action.into(),
                "--id".into(),
                t.winget.clone(),
                "--exact".into(),
                "--source".into(),
                "winget".into(),
                "--interactive".into(),
                "--disable-interactivity".into(),
            ];
            if action == "install" {
                p.args.extend([
                    "--accept-package-agreements".into(),
                    "--accept-source-agreements".into(),
                ]);
            }
            p.explanation="Source WinGet officielle. Une fenêtre d’installation ou une demande UAC peut apparaître. Confirmer accepte les conditions du paquet et de la source.".into();
        }
        "apt" if env.os == "linux" && !t.apt.is_empty() => {
            if !available(&env, "apt-get") || !available(&env, "dpkg-query") {
                return Err("APT/DPKG est absent de cet environnement".into());
            }
            let (c, text) = probe(&env, "apt-cache", &["policy", &t.apt])?;
            if action == "install"
                && (c != 0
                    || !text
                        .lines()
                        .any(|s| s.contains("Candidate:") && !s.contains("(none)")))
            {
                return Err("Paquet absent des index APT. Actualiser les index de la distribution puis réessayer.".into());
            }
            let root = probe(&env, "id", &["-u"]).is_ok_and(|(c, s)| c == 0 && s.trim() == "0");
            p.privileged = !root;
            p.program = if root { "apt-get" } else { "sudo" }.into();
            if !root {
                if !available(&env, "sudo") {
                    return Err(
                        "sudo est absent : ouvrir une session autorisée ou configurer sudo".into(),
                    );
                }
                p.args.extend(["--".into(), "apt-get".into()]);
            }
            p.args.extend([
                if action == "install" {
                    "install"
                } else {
                    "remove"
                }
                .into(),
                "--".into(),
                t.apt.clone(),
            ]);
            p.dependencies = vec!["apt-get".into(), "dpkg-query".into()];
            p.explanation="APT affichera ses dépendances et demandera sa confirmation. sudo peut demander le mot de passe dans le terminal de l’installation; cette saisie n’est pas journalisée par Cykit. Ne ferme pas Cykit pendant DPKG.".into();
        }
        _ => p = crate::package_adapters::alternative(manager, t, &env, action)?,
    }
    Ok(p)
}
#[tauri::command]
pub async fn toolbox_plan(
    id: String,
    environment: String,
    action: String,
    manager: String,
) -> Result<Plan, String> {
    spawn_blocking(move || plan(&id, &environment, &action, &manager))
        .await
        .map_err(|_| "Plan indisponible".to_owned())?
}
pub fn favorite(app: &AppHandle, id: &str) -> Result<bool, String> {
    let db = crate::preferences::open(&crate::preferences::database_path(app)?)
        .map_err(|e| e.to_string())?;
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM tool_favorites WHERE tool_id=?1)",
        [id],
        |r| r.get(0),
    )
    .map_err(|e| e.to_string())
}
#[tauri::command]
pub fn toolbox_favorites(app: AppHandle) -> Result<Vec<String>, String> {
    registry()
        .iter()
        .filter_map(|t| match favorite(&app, &t.id) {
            Ok(true) => Some(Ok(t.id.clone())),
            Ok(false) => None,
            Err(e) => Some(Err(e)),
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_is_unique() {
        let all = registry();
        assert!(all.len() >= 70);
        let ids: std::collections::HashSet<_> = all.iter().map(|t| &t.id).collect();
        assert_eq!(ids.len(), all.len());
        for t in all {
            assert!(t.url.starts_with("https://"));
            assert!(t
                .binary
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)));
            assert!(!t.description.is_empty());
        }
    }
    #[test]
    fn refuses_untrusted_plans_before_execution() {
        assert!(plan("nmap; echo injected", "local", "install", "auto").is_err());
        assert!(plan("nmap", "local", "exec", "auto").is_err());
        assert!(plan("nmap", "local", "install", "shell").is_err());
        let env = resolve("local").unwrap();
        assert!(crate::package_adapters::alternative(
            "git",
            get("wireshark").unwrap(),
            &env,
            "install"
        )
        .is_err());
    }
}
