use serde::{Deserialize, Serialize};
use std::{io::Read, sync::Mutex, time::Duration};
use tauri::{async_runtime::spawn_blocking, AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};
use zeroize::Zeroizing;

const API: &str = "https://api.github.com/repos/Alln13k/Cykit";
const TOKEN: &str = "io.github.alln13k.cykit:github-updates";

#[derive(Default)]
pub struct Updates(pub Mutex<Option<Update>>);

#[derive(Deserialize)]
struct Asset {
    name: String,
    url: String,
}
#[derive(Deserialize)]
struct Release {
    assets: Vec<Asset>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    version: String,
    notes: String,
}

fn safe_asset(url: &str) -> bool {
    url.strip_prefix(&format!("{API}/releases/assets/"))
        .is_some_and(|id| !id.is_empty() && id.bytes().all(|c| c.is_ascii_digit()))
}

fn read_token() -> Result<Option<Zeroizing<Vec<u8>>>, String> {
    #[cfg(windows)]
    {
        crate::vault::read(TOKEN)
    }
    #[cfg(not(windows))]
    {
        Ok(None)
    }
}

fn json_response(
    client: &reqwest::blocking::Client,
    url: &str,
    token: Option<&str>,
    asset: bool,
) -> Result<serde_json::Value, String> {
    let mut request = client.get(url).header(
        "Accept",
        if asset {
            "application/octet-stream"
        } else {
            "application/vnd.github+json"
        },
    );
    if let Some(token) = token {
        request = request.bearer_auth(token);
    }
    let response = request.send().map_err(|_| "updateNetworkError")?;
    match response.status().as_u16() {
        401 | 403 => return Err("updateAccessDenied".into()),
        404 => return Err("updateReleaseUnavailable".into()),
        200 => (),
        _ => return Err("updateNetworkError".into()),
    }
    let mut bytes = Vec::new();
    response
        .take(1_048_577)
        .read_to_end(&mut bytes)
        .map_err(|_| "updateNetworkError")?;
    if bytes.len() > 1_048_576 {
        return Err("updateInvalidManifest".into());
    }
    serde_json::from_slice(&bytes).map_err(|_| "updateInvalidManifest".into())
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Option<UpdateInfo>, String> {
    let _guard = app.state::<crate::install::InstallState>().acquire()?;
    *app.state::<Updates>()
        .0
        .lock()
        .map_err(|_| "updateUnavailable")? = None;
    let (manifest, token) = spawn_blocking(|| {
        let token = read_token()?;
        let value = token
            .as_ref()
            .map(|t| std::str::from_utf8(t).map_err(|_| "updateAccessDenied"))
            .transpose()?;
        let client = reqwest::blocking::Client::builder()
            .https_only(true)
            .user_agent("Cykit Updater")
            .timeout(Duration::from_secs(20))
            .build()
            .map_err(|_| "updateNetworkError")?;
        let release: Release = serde_json::from_value(json_response(
            &client,
            &format!("{API}/releases/latest"),
            value,
            false,
        )?)
        .map_err(|_| "updateInvalidManifest")?;
        let asset = release
            .assets
            .iter()
            .find(|a| a.name == "latest.json" && safe_asset(&a.url))
            .ok_or("updateManifestMissing")?;
        let manifest = json_response(&client, &asset.url, value, true)?;
        Ok::<_, String>((manifest, token))
    })
    .await
    .map_err(|_| "updateUnavailable")??;
    let mut builder = app.updater_builder().timeout(Duration::from_secs(120));
    if let Some(token) = token {
        let mut header =
            reqwest::header::HeaderValue::from_bytes(&[b"Bearer ", token.as_slice()].concat())
                .map_err(|_| "updateAccessDenied")?;
        header.set_sensitive(true);
        builder = builder
            .header("Authorization", header)
            .map_err(|_| "updateAccessDenied")?;
    }
    let update = builder
        .build()
        .map_err(|_| "updateUnavailable")?
        .restore_update(manifest)
        .map_err(|_| "updateInvalidManifest")?;
    if let Some(ref update) = update {
        if !safe_asset(update.download_url.as_str()) {
            return Err("updateInvalidManifest".into());
        }
    }
    let info = update.as_ref().map(|u| UpdateInfo {
        version: u.version.clone(),
        notes: u.body.clone().unwrap_or_default(),
    });
    *app.state::<Updates>()
        .0
        .lock()
        .map_err(|_| "updateUnavailable")? = update;
    Ok(info)
}

#[tauri::command]
pub async fn update_install(app: AppHandle, confirmed: bool) -> Result<(), String> {
    if !confirmed {
        return Err("updateNotConfirmed".into());
    }
    let _guard = app.state::<crate::install::InstallState>().acquire()?;
    if app.state::<crate::terminals::Terminals>().has_terminals() {
        return Err("updateTerminalsOpen".into());
    }
    let update = app
        .state::<Updates>()
        .0
        .lock()
        .map_err(|_| "updateUnavailable")?
        .take()
        .ok_or("updateCheckRequired")?;
    let bytes = update
        .download(|_, _| {}, || {})
        .await
        .map_err(|_| "updateDownloadFailed")?;
    update
        .verify(&bytes)
        .map_err(|_| "updateSignatureInvalid")?;
    app.emit("update-installing", ()).ok();
    update.install(bytes).map_err(|_| "updateInstallFailed")?;
    #[cfg(not(windows))]
    app.restart();
    #[cfg(windows)]
    {
        Ok(())
    }
}

#[tauri::command]
pub async fn update_token_save(token: String) -> Result<(), String> {
    let token = Zeroizing::new(token);
    if token.is_empty()
        || token.len() > 1024
        || !token
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_')
    {
        return Err("updateInvalidToken".into());
    }
    spawn_blocking(move || crate::vault::write(TOKEN, token.as_bytes()))
        .await
        .map_err(|_| "vaultUnavailable".to_owned())?
}

#[tauri::command]
pub async fn update_token_delete() -> Result<(), String> {
    spawn_blocking(|| crate::vault::delete(TOKEN))
        .await
        .map_err(|_| "vaultUnavailable".to_owned())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Write, net::TcpListener};

    fn serve(status: &str, body: &str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0; 4096];
            assert!(stream.read(&mut buffer).unwrap() > 0);
            stream.write_all(response.as_bytes()).ok();
        });
        url
    }

    #[test]
    fn github_errors_and_invalid_metadata_do_not_become_updates() {
        let client = reqwest::blocking::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(3))
            .build()
            .unwrap();
        for (status, body, expected) in [
            ("401 Unauthorized", "", "updateAccessDenied"),
            ("403 Forbidden", "", "updateAccessDenied"),
            ("404 Not Found", "", "updateReleaseUnavailable"),
            ("500 Internal Server Error", "", "updateNetworkError"),
            ("200 OK", "broken json", "updateInvalidManifest"),
        ] {
            assert_eq!(
                json_response(&client, &serve(status, body), None, false).unwrap_err(),
                expected
            );
        }
        assert!(json_response(&client, &serve("200 OK", r#"{"assets":[]}"#), None, false).is_ok());
        assert_eq!(
            json_response(
                &client,
                &serve("200 OK", &"x".repeat(1_048_577)),
                None,
                true
            )
            .unwrap_err(),
            "updateInvalidManifest"
        );
    }
    #[test]
    fn download_urls_are_limited_to_this_repositories_assets() {
        assert!(safe_asset(&format!("{API}/releases/assets/123")));
        for value in [
            "https://evil.example/123",
            "https://api.github.com/repos/other/repo/releases/assets/123",
            "https://api.github.com/repos/Alln13k/Cykit/releases/assets/123?x=1",
            "https://api.github.com/repos/Alln13k/Cykit/releases/assets/",
        ] {
            assert!(!safe_asset(value));
        }
    }
}
