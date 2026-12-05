import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";

type Update = { version: string; notes: string };

export function Updates({ english, expanded }: { english: boolean; expanded: boolean }) {
  const [update, setUpdate] = useState<Update | null>(null);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState("");
  const dialog = useRef<HTMLDialogElement>(null);
  const started = useRef(false);
  const t = (fr: string, en: string) => english ? en : fr;

  function failure(error: unknown) {
    const code = String(error);
    if (["updateAccessDenied", "updateReleaseUnavailable"].includes(code)) {
      setStatus(t("La version publique est temporairement indisponible. Réessaie plus tard.", "The public release is temporarily unavailable. Try again later."));
    } else if (code === "updateTerminalsOpen") {
      setStatus(t("Ferme les terminaux ouverts, puis vérifie à nouveau la version.", "Close open terminals, then check for updates again."));
    } else {
      setStatus(t("Opération impossible. Vérifie ta connexion et réessaie.", "Operation failed. Check your connection and try again.") + ` (${code})`);
    }
  }

  async function check() {
    setBusy(true); setStatus(""); setUpdate(null);
    try {
      const next = await invoke<Update | null>("update_check");
      setUpdate(next);
      if (!next) setStatus(t("Cykit est à jour.", "Cykit is up to date."));
    } catch (error) { failure(error); }
    finally { setBusy(false); }
  }

  useEffect(() => {
    if (started.current) return;
    started.current = true;
    void check();
  }, []);

  async function install() {
    dialog.current?.close(); setBusy(true);
    setStatus(t("Téléchargement et vérification de la mise à jour…", "Downloading and verifying the update…"));
    try { await invoke("update_install", { confirmed: true }); }
    catch (error) { failure(error); setUpdate(null); setBusy(false); }
  }

  return <section className="about pane" hidden={!expanded && !update} aria-label={t("Mises à jour", "Updates")}>
    <h2>{t("Mises à jour", "Updates")}</h2>
    {update && <><p>{t("Une nouvelle version est disponible :", "A new version is available:")} <strong>{update.version}</strong></p><p style={{ whiteSpace: "pre-wrap" }}>{update.notes}</p></>}
    <div className="platforms">
      <button type="button" className="secondary" disabled={busy} onClick={() => void check()}>{t("Vérifier les mises à jour", "Check for updates")}</button>
      {update && <button type="button" className="primary" disabled={busy} onClick={() => dialog.current?.showModal()}>{t("Mettre à jour", "Update now")}</button>}
    </div>
    {(busy || status) && <p role="status">{status || t("Vérification…", "Checking…")}</p>}
    <dialog ref={dialog} className="page-search pane">
      <h2>{t("Installer la mise à jour ?", "Install the update?")}</h2>
      <p>{t("Enregistre tes notes et ferme tes terminaux. Cykit se fermera pour lancer l’installateur. Tes données locales seront conservées.", "Save your notes and close your terminals. Cykit will close to launch the installer. Your local data will be preserved.")}</p>
      <div className="platforms"><button className="secondary" onClick={() => dialog.current?.close()}>{t("Annuler", "Cancel")}</button><button className="primary" onClick={() => void install()}>{t("Mettre à jour", "Update now")}</button></div>
    </dialog>
  </section>;
}
