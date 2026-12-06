import { Button } from "./ui.tsx";
import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { DatabaseBackup, RefreshCw } from "lucide-react";

type Backup = { fileName: string; createdAt: number; size: number };

export function Backups({ english }: { english: boolean }) {
  const [list, setList] = useState<Backup[]>([]);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState("");
  const [selected, setSelected] = useState<Backup>();
  const dialog = useRef<HTMLDialogElement>(null);
  const t = (fr: string, en: string) => english ? en : fr;
  async function refresh() { setList(await invoke<Backup[]>("backup_list")); }
  useEffect(() => { void refresh().catch(() => setStatus(t("Sauvegardes indisponibles.", "Backups unavailable."))); }, []);
  async function create() {
    setBusy(true); setStatus("");
    try { await invoke("backup_create"); await refresh(); setStatus(t("Sauvegarde créée.", "Backup created.")); }
    catch { setStatus(t("La sauvegarde n’a pas pu être créée.", "Could not create the backup.")); }
    finally { setBusy(false); }
  }
  async function restore() {
    if (!selected) return;
    setBusy(true); setStatus("");
    try { await invoke("backup_restore", { fileName: selected.fileName, confirmed: true }); }
    catch (error) { setStatus(String(error) === "backupTerminalsOpen" ? t("Ferme les terminaux avant de restaurer.", "Close terminals before restoring.") : t("Restauration impossible. Tes données actuelles sont conservées.", "Could not restore. Your current data is preserved.")); setBusy(false); dialog.current?.close(); }
  }
  return <section className="settings-section about pane">
    <div className="settings-section__head"><h2>{t("Sauvegardes", "Backups")}</h2><p>{t("Une sauvegarde automatique par jour de la base Cykit. Les fichiers de tes exercices et les clés du coffre ne sont pas copiés.", "Daily automatic backups of the Cykit database. Exercise files and credential vault keys are not copied.")}</p></div>
    <div className="backup-list">{list.length === 0 && <p>{t("Aucune sauvegarde pour l’instant.", "No backups yet.")}</p>}{list.slice(0, 12).map(backup => <div className="backup-row" key={backup.fileName}><DatabaseBackup size={18} /><div><strong>{new Date(backup.createdAt * 1000).toLocaleString(english ? "en" : "fr")}</strong><small className="faint mono">{backup.fileName}</small></div><span className="faint">{Math.ceil(backup.size / 1024)} Ko</span><Button type="button" className="secondary" disabled={busy} onClick={() => { setSelected(backup); dialog.current?.showModal(); }}>{t("Restaurer", "Restore")}</Button></div>)}</div>
    <div className="platforms"><Button type="button" className="secondary" disabled={busy} onClick={() => void create()}><DatabaseBackup size={16} />{t("Sauvegarder maintenant", "Back up now")}</Button><Button type="button" className="secondary" disabled={busy} onClick={() => void refresh().catch(() => setStatus(t("Sauvegardes indisponibles.", "Backups unavailable.")))}><RefreshCw size={16} />{t("Actualiser", "Refresh")}</Button></div>
    {status && <p role="status">{status}</p>}
    <dialog ref={dialog} className="page-search pane"><h2>{t("Restaurer cette sauvegarde ?", "Restore this backup?")}</h2><p>{t("Enregistre tes notes et ferme tes terminaux. L’état actuel sera sauvegardé avant la restauration. Les sessions, notes et réglages reviendront à cette date, puis Cykit redémarrera.", "Save your notes and close terminals. Your current state will be backed up first. Sessions, notes and settings will return to this date, then Cykit will restart.")}</p><div className="platforms"><Button className="secondary" disabled={busy} onClick={() => dialog.current?.close()}>{t("Annuler", "Cancel")}</Button><Button className="primary" disabled={busy} onClick={() => void restore()}>{t("Restaurer et redémarrer", "Restore and restart")}</Button></div></dialog>
  </section>;
}
