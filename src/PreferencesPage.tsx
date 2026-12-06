import { Button, Input, Select } from "./ui.tsx";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { RootMeSettings } from "./Notebook.tsx";
import { ThemeSettings } from "./ThemeSettings.tsx";
import { Backups } from "./Backups.tsx";
import { GroqSettings } from "./Assistant.tsx";
import type { Copy } from "./copy.ts";
import type { Appearance, Locale, Preferences } from "./preferences.ts";
import type { Mode } from "./themes.ts";

export function PreferencesPage({ initial, labels, mode, onPreview, onAppearanceSave, onSave }: {
  initial: Preferences;
  labels: Copy;
  mode: Mode;
  onPreview: (appearance: Appearance) => void;
  onAppearanceSave: (appearance: Appearance) => Promise<void>;
  onSave: (preferences: Preferences) => Promise<void>;
}) {
  const [draft, setDraft] = useState(initial);
  const [appearance, setAppearance] = useState(initial.appearance);
  const [saving, setSaving] = useState(false);
  const [message, setMessage] = useState<"saved" | "error">();
  const [appearanceStatus, setAppearanceStatus] = useState<"saving" | "saved" | "error">();
  const timer = useRef<number | undefined>(undefined);
  const pending = useRef<Appearance | undefined>(undefined);
  const queue = useRef(Promise.resolve());
  const savedAppearance = useRef(initial.appearance);
  const revision = useRef(0);
  const english = labels.nav.accueil === "Home";
  const t = (fr: string, en: string) => english ? en : fr;

  function flush() {
    const next = pending.current;
    if (!next) return;
    pending.current = undefined;
    const currentRevision = revision.current;
    queue.current = queue.current.then(async () => {
      try {
        await onAppearanceSave(next);
        savedAppearance.current = next;
        if (revision.current === currentRevision) setAppearanceStatus("saved");
      } catch {
        if (revision.current === currentRevision) {
          setAppearance(savedAppearance.current);
          onPreview(savedAppearance.current);
          setAppearanceStatus("error");
        }
      }
    });
  }

  useEffect(() => () => { window.clearTimeout(timer.current); flush(); }, []);

  function editAppearance(next: Appearance) {
    revision.current++;
    setAppearance(next);
    onPreview(next);
    pending.current = next;
    setAppearanceStatus("saving");
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(flush, 300);
  }

  function edit(update: Partial<Preferences>) {
    setDraft(current => ({ ...current, ...update }));
    setMessage(undefined);
  }

  async function save(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (saving) return;
    setSaving(true);
    flush();
    await queue.current;
    try { await onSave({ ...draft, appearance: savedAppearance.current }); setMessage("saved"); }
    catch { setMessage("error"); }
    finally { setSaving(false); }
  }

  return <>
    <header className="page-header"><h1>{labels.nav.reglages}</h1></header>
    <div className="settings">
      <ThemeSettings value={appearance} mode={mode} english={english} onChange={editAppearance} />
      {appearanceStatus && <p role={appearanceStatus === "error" ? "alert" : "status"}>{appearanceStatus === "saving" ? labels.saving : appearanceStatus === "error" ? labels.saveError : t("Apparence enregistrée automatiquement.", "Appearance saved automatically.")}</p>}
      <form className="settings" onSubmit={event => void save(event)}>
        <fieldset className="settings-section about pane" disabled={saving}>
          <legend className="visually-hidden">{t("Général", "General")}</legend><h2>{t("Général", "General")}</h2>
          <label className="setting-row"><span>{labels.language}</span><Select value={draft.locale} onChange={event => edit({ locale: event.currentTarget.value as Locale })}><option value="fr">{labels.french}</option><option value="en">{labels.english}</option></Select></label>
          <label className="setting-row"><span>{labels.goal} ({labels.minutes})</span><Input type="number" min="15" max="10080" required value={draft.weeklyGoalMinutes || ""} onChange={event => edit({ weeklyGoalMinutes: Number(event.target.value) })} /></label>
          <label className="setting-row"><span>{labels.notifications}</span><Input type="checkbox" className="switch" checked={draft.notifications} onChange={event => edit({ notifications: event.target.checked })} /></label>
          <label className="setting-row"><span>{labels.browser}</span><Input type="checkbox" className="switch" checked={draft.browser} onChange={event => edit({ browser: event.target.checked })} /></label>
        </fieldset>
        <fieldset className="settings-section about pane" disabled={saving}>
          <legend className="visually-hidden">{t("Sauvegardes et mises à jour", "Backups and updates")}</legend><h2>{t("Sauvegardes et mises à jour", "Backups and updates")}</h2>
          <label className="setting-row"><span>{t("Nombre de sauvegardes conservées", "Backups to keep")}</span><Input type="number" min="1" max="90" required value={draft.backupKeep || ""} onChange={event => edit({ backupKeep: Number(event.target.value) })} /></label>
          <label className="setting-row"><span>{t("Vérifier automatiquement au démarrage", "Check for updates at startup")}</span><Input type="checkbox" className="switch" checked={draft.checkUpdates} onChange={event => edit({ checkUpdates: event.target.checked })} /></label>
        </fieldset>
        <div className="settings-submit"><Button type="submit" className="primary" disabled={saving}>{saving ? labels.saving : labels.save}</Button>{message && <span role={message === "error" ? "alert" : "status"}>{message === "saved" ? labels.saved : labels.saveError}</span>}</div>
      </form>
      <Backups english={english} />
      <GroqSettings />
      <RootMeSettings english={english} />
    </div>
  </>;
}
