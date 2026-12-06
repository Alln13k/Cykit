use crate::{
    environments::{available, probe, Environment},
    toolbox::{Plan, Tool},
};

pub fn alternative(
    manager: &str,
    t: &Tool,
    env: &Environment,
    action: &str,
) -> Result<Plan, String> {
    if manager == "git" {
        if env.os != "linux" || !available(env, "git") || !available(env, "pipx") {
            return Err("Git et pipx sont nécessaires dans Linux/WSL".into());
        }
        let (repo, package) = match t.id.as_str() {
            "rsactftool" => ("https://github.com/RsaCtfTool/RsaCtfTool.git", "rsactftool"),
            "sherlock" => (
                "https://github.com/sherlock-project/sherlock.git",
                "sherlock-project",
            ),
            _ => return Err("Aucun dépôt Git approuvé pour cet outil".into()),
        };
        if action == "install" {
            let (code, _) = probe(env, "git", &["ls-remote", "--exit-code", repo, "HEAD"])?;
            if code != 0 {
                return Err("Dépôt officiel inaccessible".into());
            }
        }
        return Ok(Plan { tool:t.id.clone(),environment:env.id.clone(),action:action.into(),manager:"git".into(),program:"pipx".into(),args:vec![action.into(),if action=="install"{format!("git+{repo}")}else{package.into()}],privileged:false,dependencies:vec!["git".into(),"pipx".into(),"Python 3 et dépendances de compilation".into()],explanation:format!("Source officielle : {repo}. Git est appelé par pipx; compilation et installation dans un environnement Python isolé, sans sudo. La révision suivie est HEAD du dépôt officiel.") });
    }
    let package=match(manager,t.id.as_str()){
        ("pipx","sherlock")=>"sherlock-project",("pipx","volatility3")=>"volatility3",("pipx","frida")=>"frida-tools",("pipx","pwntools")=>"pwntools",("pipx","dirsearch")=>"dirsearch",
        ("cargo","rustscan")=>"rustscan",("cargo","feroxbuster")=>"feroxbuster",
        ("choco","nmap")|("scoop","nmap")=>"nmap",("choco","wireshark")|("scoop","wireshark")=>"wireshark",("choco","git")|("scoop","git")=>"git",("choco","python3")|("scoop","python3")=>"python",
        _=>return Err("Aucun paquet approuvé pour cet outil et cet adaptateur; utiliser APT/WinGet ou la documentation officielle".into())};
    if matches!(manager, "choco" | "scoop") && env.os != "windows" {
        return Err("Gestionnaire Windows incompatible avec cette cible".into());
    }
    if matches!(manager, "pipx" | "cargo") && env.os != "linux" {
        return Err("Cet adaptateur est prévu ici pour Linux/WSL".into());
    }
    if !available(env, manager) {
        return Err(format!("Gestionnaire absent : {manager}"));
    }
    let (program, args, dependencies) = match manager {
        "pipx" => {
            if !available(env, "python3") {
                return Err("Python 3 absent".into());
            }
            if action == "install" {
                let (c, text) =
                    probe(env, "python3", &["-m", "pip", "index", "versions", package])?;
                if c != 0 {
                    return Err(format!("Paquet PyPI non vérifié : {text}"));
                }
            }
            (
                "pipx".to_owned(),
                vec![action.into(), package.into()],
                vec!["python3".into(), "pipx".into()],
            )
        }
        "cargo" => {
            if action == "install" {
                let (c, text) = probe(env, "cargo", &["search", "--limit", "1", package])?;
                if c != 0 || !text.contains(&format!("{package} =")) {
                    return Err("Paquet Cargo non trouvé dans le registre configuré".into());
                }
            }
            let mut args = vec![action.into(), package.into()];
            if action == "install" {
                args.push("--locked".into());
            }
            (
                "cargo".into(),
                args,
                vec![
                    "cargo".into(),
                    "rustc et outils de compilation de la distribution".into(),
                ],
            )
        }
        "choco" => {
            let (c, text) = probe(env, "choco", &["info", package, "--limit-output"])?;
            if c != 0 || !text.to_lowercase().contains(package) {
                return Err("Paquet Chocolatey non trouvé".into());
            }
            (
                "choco".into(),
                vec![action.into(), package.into()],
                vec!["choco".into()],
            )
        }
        "scoop" => {
            let (c, _) = probe(env, "scoop", &["info", package])?;
            if c != 0 {
                return Err("Paquet absent des buckets Scoop configurés".into());
            }
            (
                "scoop".into(),
                vec![action.into(), package.into()],
                vec!["scoop".into()],
            )
        }
        _ => return Err("Adaptateur inconnu".into()),
    };
    Ok(Plan{tool:t.id.clone(),environment:env.id.clone(),action:action.into(),manager:manager.into(),program,args,privileged:manager=="choco",dependencies,explanation:format!("Paquet approuvé : {package}. Registre et sources configurés par le gestionnaire. Les dépendances et confirmations apparaissent dans le terminal; aucune élévation ou acceptation implicite par Cykit.")})
}
