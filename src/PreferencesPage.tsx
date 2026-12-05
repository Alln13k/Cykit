import { RootMeSettings } from "./Notebook.tsx";
import { useState, type FormEvent } from "react";
import type { Copy } from "./copy.ts";
import { validAccent, type Locale, type Preferences } from "./preferences.ts";

const accents = [
  { id: "blue", value: "#3D9BFF" },
  { id: "red", value: "#F57978" },
  { id: "purple", value: "#B9A1F9" },
  { id: "green", value: "#64C99B" },
] as const;

export function PreferencesPage({ initial, labels, onPreview, onSave }: {
  initial: Preferences;
  labels: Copy;
  onPreview: (accent: string) => void;
  onSave: (preferences: Preferences) => Promise<void>;
}) {
  const [draft, setDraft] = useState(initial);
  const [saving, setSaving] = useState(false);
  const [message, setMessage] = useState<"saved" | "error">();
  const invalidAccent = !validAccent.test(draft.accent);

  function edit(update: Partial<Preferences>) {
    setDraft((current) => ({ ...current, ...update }));
    setMessage(undefined);
    if (update.accent && validAccent.test(update.accent)) onPreview(update.accent);
  }

  async function save(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (invalidAccent || saving) return;
    setSaving(true);
    try {
      await onSave({ ...draft, accent: draft.accent.toUpperCase() });
      setMessage("saved");
    } catch {
      setMessage("error");
    } finally {
      setSaving(false);
    }
  }

  return (
    <>
      <header className="page-header"><h1>{labels.nav.reglages}</h1></header>
      <form className="settings" onSubmit={(event) => void save(event)}>
        <fieldset className="about pane" disabled={saving}>
          <legend className="visually-hidden">{labels.titleAppearance}</legend>
          <h2 aria-hidden="true">{labels.titleAppearance}</h2>
          <label className="field">{labels.language}
            <select value={draft.locale} onChange={(event) => edit({ locale: event.currentTarget.value as Locale })}>
              <option value="fr">{labels.french}</option>
              <option value="en">{labels.english}</option>
            </select>
          </label>
          <div className="field">
            <span id="accent-colors">{labels.accent}</span>
            <div className="swatches" role="group" aria-labelledby="accent-colors">
              {accents.map(({ id, value }, index) => (
                <button key={id} type="button" className={`swatch swatch-${id}`} aria-pressed={draft.accent.toUpperCase() === value}
                  onClick={() => edit({ accent: value })}>{labels.colors[index]}</button>
              ))}
            </div>
          </div>
          <div className="color-custom">
            <label className="field">{labels.custom}
              <input type="color" value={invalidAccent ? initial.accent : draft.accent}
                onChange={(event) => edit({ accent: event.currentTarget.value })} />
            </label>
            <label className="field">{labels.hex}
              <input type="text" maxLength={7} value={draft.accent} aria-invalid={invalidAccent}
                aria-describedby={invalidAccent ? "hex-error" : undefined} onChange={(event) => edit({ accent: event.currentTarget.value })} />
            </label>
          </div>
          {invalidAccent && <p className="inline-error" id="hex-error">{labels.invalidHex}</p>}
        </fieldset>
        <fieldset className="about pane" disabled={saving}>
          <legend className="visually-hidden">{labels.training}</legend>
          <h2 aria-hidden="true">{labels.training}</h2>
          <label className="field">{labels.goal} ({labels.minutes})
            <input type="number" min="15" max="10080" required value={draft.weeklyGoalMinutes || ""}
              onChange={(event) => edit({ weeklyGoalMinutes: Number(event.currentTarget.value) })} />
          </label>
          <label className="check"><input type="checkbox" checked={draft.notifications}
            onChange={(event) => edit({ notifications: event.currentTarget.checked })} />{labels.notifications}</label>
          <label className="check"><input type="checkbox" checked={draft.browser}
            onChange={(event) => edit({ browser: event.currentTarget.checked })} />{labels.browser}</label>
        </fieldset>
        <div className="settings-submit">
          <button type="submit" className="primary" disabled={saving || invalidAccent}>{saving ? labels.saving : labels.save}</button>
          {message === "saved" && <span role="status">{labels.saved}</span>}
          {message === "error" && <span role="alert" className="inline-error">{labels.saveError}</span>}
        </div>
      </form>
      <RootMeSettings english={labels.nav.accueil === "Home"} />
    </>
  );
}
