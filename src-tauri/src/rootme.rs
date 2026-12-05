use serde::{Deserialize, Serialize};
use std::{
    io::Read,
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{async_runtime::spawn_blocking, AppHandle};
use tauri::{Manager, State};
use zeroize::Zeroizing;

const LEGACY_ROOTME_TARGET: &str = "io.github.7myo.cylearn:root-me";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Challenge {
    id: u32,
    title: String,
    description: String,
}

#[derive(Default)]
pub struct RootMeState(Mutex<Option<Challenge>>);

fn client() -> Result<reqwest::blocking::Client, &'static str> {
    reqwest::blocking::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(15))
        .user_agent("Cykit/0.7 RootMeIntegration")
        .build()
        .map_err(|_| "rootmeNetworkUnavailable")
}

fn decode(id: u32, body: &[u8]) -> Result<Challenge, &'static str> {
    let value: serde_json::Value =
        serde_json::from_slice(body).map_err(|_| "rootmeInvalidResponse")?;
    let title = value
        .get("titre")
        .and_then(|v| v.as_str())
        .ok_or("rootmeInvalidResponse")?;
    let description = value
        .get("descriptif")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if title.is_empty() || title.len() > 200 || description.len() > 10000 {
        return Err("rootmeInvalidResponse");
    }
    Ok(Challenge {
        id,
        title: title.to_owned(),
        description: description.to_owned(),
    })
}

fn response(id: u32, response: reqwest::blocking::Response) -> Result<Challenge, &'static str> {
    match response.status().as_u16() {
        200 => {}
        401 | 403 => return Err("rootmeAuthenticationFailed"),
        404 => return Err("rootmeChallengeMissing"),
        429 => return Err("rootmeRateLimited"),
        _ => return Err("rootmeHttpError"),
    }
    if response.content_length().is_some_and(|size| size > 65536) {
        return Err("rootmeInvalidResponse");
    }
    let mut body = Vec::new();
    response
        .take(65537)
        .read_to_end(&mut body)
        .map_err(|_| "rootmeNetworkUnavailable")?;
    if body.len() > 65536 {
        return Err("rootmeInvalidResponse");
    }
    decode(id, &body)
}

#[tauri::command]
pub async fn rootme_preview(app: AppHandle, id: u32) -> Result<Challenge, String> {
    if id == 0 || id > 1_000_000_000 {
        return Err("invalidChallengeId".to_owned());
    }
    spawn_blocking(move || {
        *app.state::<RootMeState>()
            .0
            .lock()
            .map_err(|_| "rootmeUnavailable")? = None;
        let key = read_key(&app)?.ok_or("rootmeKeyMissing")?;
        let key = std::str::from_utf8(&key).map_err(|_| "invalidApiKey")?;
        if !valid_key(key) {
            return Err("invalidApiKey".to_owned());
        }
        let cookie = Zeroizing::new(format!("api_key={key}"));
        let mut header =
            reqwest::header::HeaderValue::from_str(&cookie).map_err(|_| "invalidApiKey")?;
        header.set_sensitive(true);
        let received = client()?
            .get(format!("https://api.www.root-me.org/challenges/{id}"))
            .header(reqwest::header::COOKIE, header)
            .send()
            .map_err(|_| "rootmeNetworkUnavailable")?;
        let challenge = response(id, received)?;
        *app.state::<RootMeState>()
            .0
            .lock()
            .map_err(|_| "rootmeUnavailable")? = Some(challenge.clone());
        Ok(challenge)
    })
    .await
    .map_err(|_| "rootmeUnavailable".to_owned())?
}

#[tauri::command]
pub async fn rootme_import(
    app: AppHandle,
    id: u32,
    confirmed: bool,
    _state: State<'_, RootMeState>,
) -> Result<i64, &'static str> {
    if !confirmed {
        return Err("importNotConfirmed");
    }
    spawn_blocking(move || {
        let state = app.state::<RootMeState>();
        let mut preview = state.0.lock().map_err(|_| "rootmeUnavailable")?;
        let challenge = preview
            .as_ref()
            .filter(|item| item.id == id)
            .ok_or("rootmePreviewRequired")?;
        let db = crate::preferences::open(&crate::preferences::database_path(&app)?)
            .map_err(|_| "storageUnavailable")?;
        let session = store(&db, challenge)?;
        *preview = None;
        Ok(session)
    })
    .await
    .map_err(|_| "rootmeUnavailable")?
}

fn store(db: &rusqlite::Connection, challenge: &Challenge) -> Result<i64, &'static str> {
    let id = challenge.id;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "storageUnavailable")?
        .as_secs() as i64;
    db.execute(
        "INSERT INTO ctf_sessions(title,target,objective,created_at) VALUES(?1,?2,?3,?4)",
        rusqlite::params![
            challenge.title,
            format!("Root-Me #{id}"),
            challenge.description,
            now
        ],
    )
    .map_err(|_| "storageUnavailable")?;
    let session = db.last_insert_rowid();
    Ok(session)
}

fn target(app: &AppHandle) -> String {
    format!("{}:root-me", app.config().identifier)
}

fn read_key(app: &AppHandle) -> Result<Option<Zeroizing<Vec<u8>>>, String> {
    crate::vault::read_or_migrate(&target(app), LEGACY_ROOTME_TARGET)
}

fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 1024
        && key
            .bytes()
            .all(|b| (0x21..=0x7e).contains(&b) && !matches!(b, b'"' | b',' | b';' | b'\\'))
}

#[tauri::command]
pub async fn rootme_key_present(app: AppHandle) -> Result<bool, String> {
    spawn_blocking(move || read_key(&app).map(|key| key.is_some()))
        .await
        .map_err(|_| "vaultUnavailable".to_owned())?
}

#[tauri::command]
pub async fn rootme_key_save(app: AppHandle, key: String) -> Result<(), String> {
    let key = Zeroizing::new(key);
    if !valid_key(&key) {
        return Err("invalidApiKey".to_owned());
    }
    let target = target(&app);
    spawn_blocking(move || {
        crate::vault::write(&target, key.as_bytes())?;
        let _ = crate::vault::delete(LEGACY_ROOTME_TARGET);
        Ok(())
    })
    .await
    .map_err(|_| "vaultUnavailable".to_owned())?
}

#[tauri::command]
pub async fn rootme_key_delete(app: AppHandle) -> Result<(), String> {
    let target = target(&app);
    spawn_blocking(move || {
        crate::vault::delete(&target)?;
        crate::vault::delete(LEGACY_ROOTME_TARGET)
    })
    .await
    .map_err(|_| "vaultUnavailable".to_owned())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn import_persists_a_new_session_without_changing_existing_data() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("rootme.sqlite3");
        let db = crate::preferences::open(&path).unwrap();
        db.execute(
            "INSERT INTO ctf_sessions(title,created_at) VALUES('existing',1)",
            [],
        )
        .unwrap();
        let challenge = decode(5, br#"{"titre":"HTML","descriptif":"<p>Exercise</p>"}"#).unwrap();
        let id = store(&db, &challenge).unwrap();
        drop(db);
        let db = crate::preferences::open(&path).unwrap();
        let row: (String, String, String) = db
            .query_row(
                "SELECT title,target,objective FROM ctf_sessions WHERE id=?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(
            row,
            (
                "HTML".to_owned(),
                "Root-Me #5".to_owned(),
                "<p>Exercise</p>".to_owned()
            )
        );
        assert_eq!(
            db.query_row("SELECT title FROM ctf_sessions WHERE id=1", [], |row| {
                row.get::<_, String>(0)
            })
            .unwrap(),
            "existing"
        );
    }
    #[test]
    fn key_validation_prevents_cookie_and_header_injection() {
        assert!(valid_key("public-placeholder-token"));
        for invalid in [
            "",
            "value; session=other",
            "value\r\nHost: other",
            "with spaces",
            "\"quoted\"",
        ] {
            assert!(!valid_key(invalid));
        }
        assert!(!valid_key(&"x".repeat(1025)));
    }

    #[test]
    fn remote_schema_and_size_are_validated_without_interpreting_html() {
        let challenge = decode(
            5,
            br#"{"titre":"HTML","descriptif":"<script>text only</script>"}"#,
        )
        .unwrap();
        assert_eq!(challenge.description, "<script>text only</script>");
        assert!(decode(5, b"not json").is_err());
        assert!(decode(5, br#"{"titre":5}"#).is_err());
        let long = serde_json::json!({"titre":"x".repeat(201)}).to_string();
        assert!(decode(5, long.as_bytes()).is_err());
    }

    fn local_response(status: &str, body: &str) -> reqwest::blocking::Response {
        use std::{
            io::{Read, Write},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let reply = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nLocation: http://127.0.0.1:1/never\r\nConnection: close\r\n\r\n{body}", body.len());
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut request = [0; 4096];
            let _ = socket.read(&mut request).unwrap();
            socket.write_all(reply.as_bytes()).unwrap();
        });
        let result = reqwest::blocking::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(3))
            .build()
            .unwrap()
            .get(format!("http://{address}/challenges/5"))
            .send()
            .unwrap();
        server.join().unwrap();
        result
    }

    #[test]
    fn http_failures_redirect_and_oversized_response_are_rejected() {
        assert_eq!(
            response(5, local_response("401 Unauthorized", "denied")).unwrap_err(),
            "rootmeAuthenticationFailed"
        );
        assert_eq!(
            response(5, local_response("302 Found", "redirect")).unwrap_err(),
            "rootmeHttpError"
        );
        assert_eq!(
            response(5, local_response("429 Too Many Requests", "limited")).unwrap_err(),
            "rootmeRateLimited"
        );
        assert_eq!(
            response(5, local_response("200 OK", &"x".repeat(65537))).unwrap_err(),
            "rootmeInvalidResponse"
        );
        assert_eq!(
            response(5, local_response("200 OK", r#"{"titre":"HTML"}"#))
                .unwrap()
                .id,
            5
        );
    }
}
