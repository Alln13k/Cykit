use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Platform {
    RootMe,
    HackTheBox,
    TryHackMe,
    Github,
}

#[tauri::command]
pub async fn open_platform(platform: Platform) -> Result<(), &'static str> {
    let url = match platform {
        Platform::RootMe => "https://www.root-me.org/",
        Platform::HackTheBox => "https://www.hackthebox.com/",
        Platform::TryHackMe => "https://tryhackme.com/",
        Platform::Github => "https://github.com/Alln13k/Cykit",
    };

    tauri::async_runtime::spawn_blocking(move || open::that_detached(url))
        .await
        .map_err(|_| "platformUnavailable")?
        .map_err(|_| "platformUnavailable")
}
