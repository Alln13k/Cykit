use crate::preferences::{database_path, open};
use serde::Serialize;
use tauri::{async_runtime::spawn_blocking, AppHandle};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tool {
    id: &'static str,
    name: &'static str,
    category: &'static str,
    description: &'static str,
    example: &'static str,
    explanation: &'static str,
    url: &'static str,
    platforms: &'static str,
    favorite: bool,
}

fn tools() -> Vec<Tool> {
    vec![
        Tool { id: "wireshark", name: "Wireshark", category: "Réseau", description: "Analyse de captures réseau provenant de tes propres exercices.", example: "tshark -r exercice.pcapng -c 10", explanation: "Lit dix paquets d’un fichier local ; aucune capture réseau n’est démarrée.", url: "https://www.wireshark.org/download.html", platforms: "Windows · Linux", favorite: false },
        Tool { id: "sysinternals", name: "Microsoft Sysinternals", category: "Système", description: "Observation des processus et diagnostic du système Windows.", example: "handle.exe -p monprogramme.exe", explanation: "Liste les handles du processus indiqué. Certaines informations exigent des droits supplémentaires.", url: "https://learn.microsoft.com/en-us/sysinternals/downloads/", platforms: "Windows", favorite: false },
        Tool { id: "cyberchef", name: "CyberChef", category: "Données", description: "Encodage, décodage et analyse de données pour les exercices.", example: "From Base64 → To Hex", explanation: "Exemple de recette dans CyberChef ; utilise des données de test et sa distribution locale pour les données privées.", url: "https://github.com/gchq/CyberChef", platforms: "Windows · Linux (application web locale)", favorite: false },
        Tool { id: "powershell", name: "Windows PowerShell", category: "Système", description: "Inspection locale et apprentissage de l’environnement Windows.", example: "Get-FileHash -Algorithm SHA256 .\\exercice.txt", explanation: "Calcule l’empreinte SHA-256 d’un fichier local pour vérifier son intégrité.", url: "https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/get-filehash", platforms: "Windows (fourni par le système)", favorite: false },
    ]
}

#[tauri::command]
pub async fn tool_catalog(
    app: AppHandle,
    english: Option<bool>,
) -> Result<Vec<Tool>, &'static str> {
    let path = database_path(&app)?;
    spawn_blocking(move || {
        let db = open(&path).map_err(|_| "storageUnavailable")?;
        let mut tools = tools();
        for tool in &mut tools {
            if english.unwrap_or(false) {
                let (description, explanation) = match tool.id {
                    "wireshark" => ("Analyze network captures from your own exercises.", "Reads ten packets from a local file; no live capture is started."),
                    "sysinternals" => ("Inspect processes and diagnose Windows systems.", "Lists handles owned by the named process. Some details require additional permissions."),
                    "cyberchef" => ("Encode, decode and analyze exercise data.", "Example CyberChef recipe. Use test data and the local distribution for private information."),
                    _ => ("Inspect local files and learn the Windows environment.", "Computes the SHA-256 digest of a local file to check its integrity."),
                };
                tool.description = description; tool.explanation = explanation;
            }
            tool.favorite = db
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM tool_favorites WHERE tool_id=?1)",
                    [tool.id],
                    |row| row.get(0),
                )
                .map_err(|_| "storageUnavailable")?;
        }
        Ok(tools)
    })
    .await
    .map_err(|_| "storageUnavailable")?
}

#[tauri::command]
pub async fn tool_favorite(app: AppHandle, id: String, favorite: bool) -> Result<(), &'static str> {
    if !tools().iter().any(|tool| tool.id == id) {
        return Err("invalidTool");
    }
    let path = database_path(&app)?;
    spawn_blocking(move || {
        let db = open(&path).map_err(|_| "storageUnavailable")?;
        if favorite {
            db.execute(
                "INSERT OR IGNORE INTO tool_favorites(tool_id) VALUES(?1)",
                [id],
            )
        } else {
            db.execute("DELETE FROM tool_favorites WHERE tool_id=?1", [id])
        }
        .map_err(|_| "storageUnavailable")?;
        Ok(())
    })
    .await
    .map_err(|_| "storageUnavailable")?
}

#[tauri::command]
pub async fn tool_open(id: String) -> Result<(), &'static str> {
    let url = tools()
        .into_iter()
        .find(|tool| tool.id == id)
        .ok_or("invalidTool")?
        .url;
    spawn_blocking(move || open::that_detached(url))
        .await
        .map_err(|_| "platformUnavailable")?
        .map_err(|_| "platformUnavailable")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_has_unique_identifiers_and_https_sources() {
        let tools = tools();
        let ids: std::collections::HashSet<_> = tools.iter().map(|tool| tool.id).collect();
        assert_eq!(ids.len(), tools.len());
        assert!(tools
            .iter()
            .all(|tool| tool.url.starts_with("https://") && !tool.example.is_empty()));
    }
}
