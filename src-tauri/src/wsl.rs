use crate::{
    environments::{inventory, resolve, wsl_path},
    toolbox::Plan,
};
use tauri::{async_runtime::spawn_blocking, AppHandle, Manager};
fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}
pub fn plan(action: &str, id: &str) -> Result<Plan, String> {
    if matches!(action, "linux-update" | "linux-upgrade") {
        let env = resolve(id)?;
        if env.os != "linux" || !crate::environments::available(&env, "apt-get") {
            return Err("Choisir une distribution Linux avec APT".into());
        }
        let root = crate::environments::probe(&env, "id", &["-u"])?.1.trim() == "0";
        if !root && !crate::environments::available(&env, "sudo") {
            return Err("sudo absent; ouvrir une session administrateur Linux".into());
        }
        let mut args = if root {
            vec![]
        } else {
            vec!["--".into(), "apt-get".into()]
        };
        args.push(
            if action == "linux-update" {
                "update"
            } else {
                "upgrade"
            }
            .into(),
        );
        if action == "linux-update" {
            args.push("--error-on=any".into());
        }
        return Ok(Plan { tool: "wsl".into(), environment: id.into(), action: action.into(), manager: "apt-maintenance".into(), program: if root {"apt-get"} else {"sudo"}.into(), args, privileged: !root,
            dependencies: vec!["apt-get".into()], explanation: "APT vérifie les signatures des dépôts configurés. Actualiser les index avant de rechercher les mises à jour. La mise à niveau demande confirmation et peut nécessiter un redémarrage Linux.".into() });
    }
    if !cfg!(windows) {
        return Err("WSL nécessite Windows".into());
    }
    let path = wsl_path()?;
    let mut p = Plan {
        tool: "wsl".into(),
        environment: "local".into(),
        action: action.into(),
        manager: "wsl".into(),
        program: path.to_string_lossy().into(),
        args: vec![],
        privileged: false,
        dependencies: vec!["Windows 10 version 2004 ou ultérieure, virtualisation et WSL2".into()],
        explanation: String::new(),
    };
    match action {
        "wsl-install" => {
            p.privileged = true;
            p.program = "powershell.exe".into();
            p.args=vec!["-NoProfile".into(),"-Command".into(),format!("$ErrorActionPreference='Stop'; $p=Start-Process -FilePath {} -ArgumentList '--install --no-distribution' -Verb RunAs -Wait -PassThru -ErrorAction Stop; exit $p.ExitCode",quote(&path.to_string_lossy()))];
            p.explanation="Windows demandera l’élévation UAC. La fenêtre système affiche l’installation; Cykit suit le code de sortie et reverifie WSL. Un redémarrage peut être requis. La virtualisation BIOS/UEFI ne peut pas être activée par Cykit.".into();
        }
        "wsl-update" => {
            p.args = vec!["--update".into()];
            p.explanation="Mise à jour officielle de WSL et de son noyau. Une autorisation Windows peut être nécessaire.".into();
        }
        "wsl-default2" => {
            p.args = vec!["--set-default-version".into(), "2".into()];
            p.explanation = "WSL2 sera utilisé pour les nouvelles distributions. Les distributions existantes ne sont pas converties.".into();
        }
        "kali-install" => {
            if !inventory().wsl_available {
                return Err("Configurer WSL et redémarrer Windows avant Kali".into());
            }
            let mut list = std::process::Command::new(&path);
            list.args(["--list", "--online"]);
            let (code, text) = crate::execution::output(list, 20)?;
            if code != 0
                || !text
                    .lines()
                    .any(|l| l.split_whitespace().next() == Some("kali-linux"))
            {
                return Err(
                    "Kali Linux absent du catalogue WSL en ligne ou réseau indisponible".into(),
                );
            }
            p.program = "powershell.exe".into();
            let exe = quote(&path.to_string_lossy());
            p.args=vec!["-NoProfile".into(),"-Command".into(),format!("& {exe} --set-default-version 2; if ($LASTEXITCODE -ne 0) {{ exit $LASTEXITCODE }}; & {exe} --install --distribution kali-linux --no-launch; exit $LASTEXITCODE")];
            p.explanation="Active WSL2 par défaut puis télécharge Kali Linux via le catalogue officiel WSL. Après son enregistrement, ouvrir Initialiser / Terminal pour choisir le premier utilisateur et son mot de passe dans le terminal Linux.".into();
        }
        "distro-start" | "distro-stop" | "distro-restart" | "distro-version2"
        | "distro-default" | "distro-delete" => {
            let env = resolve(id)?;
            if env.id == "local" {
                return Err("Choisir une distribution WSL".into());
            }
            p.action = format!("{action}:{}", env.name);
            p.args = match action {
                "distro-start" => vec![
                    "--distribution".into(),
                    env.name.clone(),
                    "--exec".into(),
                    "/bin/true".into(),
                ],
                "distro-stop" => vec!["--terminate".into(), env.name.clone()],
                "distro-default" => vec!["--set-default".into(), env.name.clone()],
                "distro-version2" => vec!["--set-version".into(), env.name.clone(), "2".into()],
                _ => vec!["--unregister".into(), env.name.clone()],
            };
            if action == "distro-restart" {
                p.program = "powershell.exe".into();
                let exe = quote(&path.to_string_lossy());
                let name = quote(&env.name);
                p.args = vec!["-NoProfile".into(), "-Command".into(), format!("& {exe} --terminate {name}; if ($LASTEXITCODE -ne 0) {{ exit $LASTEXITCODE }}; & {exe} --distribution {name} --exec /bin/true; exit $LASTEXITCODE")];
            }
            p.explanation=if action=="distro-delete"{"Suppression définitive de tous les fichiers de cette distribution. Exporter une sauvegarde avec WSL avant de confirmer."}else{"Action native WSL sur la distribution sélectionnée; le résultat sera vérifié."}.into();
            if action == "distro-version2" {
                p.explanation = "Conversion vers WSL2. Sauvegarder la distribution avant cette opération longue; ne pas interrompre la conversion.".into();
            }
        }
        _ => return Err("Action WSL inconnue".into()),
    }
    Ok(p)
}
pub fn verify(p: &Plan) -> bool {
    let inv = inventory();
    if p.action == "wsl-install" {
        return inv.wsl_available;
    }
    if p.action == "wsl-update" {
        return inv.wsl_available && !inv.status.is_empty();
    }
    if p.action == "wsl-default2" {
        return inv.wsl_available
            && inv.status.lines().any(|l| {
                let lower = l.to_lowercase();
                (lower.contains("default version") || lower.contains("version par défaut"))
                    && l.split(':').next_back().is_some_and(|s| s.trim() == "2")
            });
    }
    if p.action == "kali-install" {
        return inv
            .environments
            .iter()
            .any(|e| e.name.eq_ignore_ascii_case("kali-linux") && e.version == Some(2));
    }
    let Some((action, name)) = p.action.split_once(':') else {
        return false;
    };
    let found = inv.environments.iter().find(|e| e.name == name);
    match action {
        "distro-delete" => found.is_none(),
        "distro-default" => found.is_some_and(|e| e.default),
        "distro-start" => found.is_some_and(|e| e.running),
        "distro-restart" => found.is_some_and(|e| e.running),
        "distro-version2" => found.is_some_and(|e| e.version == Some(2)),
        "distro-stop" => found.is_some_and(|e| !e.running),
        _ => false,
    }
}
#[tauri::command]
pub async fn wsl_plan(action: String, environment: String) -> Result<Plan, String> {
    spawn_blocking(move || plan(&action, &environment))
        .await
        .map_err(|_| "Plan WSL indisponible".to_owned())?
}
#[tauri::command]
pub async fn wsl_execute(
    app: AppHandle,
    action: String,
    environment: String,
    confirmed: bool,
    typed_name: Option<String>,
) -> Result<i64, String> {
    if !confirmed {
        return Err("Confirmation nécessaire".into());
    }
    spawn_blocking(move || {
        let p = plan(&action, &environment)?;
        if matches!(
            action.as_str(),
            "distro-delete" | "distro-stop" | "distro-restart" | "distro-version2"
        ) && app.state::<crate::terminals::Terminals>().has_terminals()
        {
            return Err("Fermer les terminaux avant cette opération".into());
        }
        if action == "distro-delete" && typed_name.as_deref() != p.args.last().map(String::as_str) {
            return Err("Saisir exactement le nom de la distribution".into());
        }
        crate::jobs::start(app, p)
    })
    .await
    .map_err(|_| "Action WSL indisponible".to_owned())?
}
