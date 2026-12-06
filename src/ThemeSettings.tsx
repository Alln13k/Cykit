import { Button, Input, Select } from "./ui.tsx";
import { Check, RotateCcw } from "lucide-react";
import { DEFAULT_CUSTOM, PRESETS, mix, toRgba, type Palette, type ThemeId, type Mode, type CustomTheme, type TextSize } from "./themes.ts";
import type { Appearance } from "./preferences.ts";

export function ThemeSettings({ value, mode, english, onChange }: { value: Appearance; mode: Mode; english: boolean; onChange: (value: Appearance) => void }) {
  const t = (fr: string, en: string) => english ? en : fr;
  const custom = value.customTheme;
  const patch = (change: Partial<Appearance>) => onChange({ ...value, ...change });
  const edit = (change: Partial<CustomTheme>) => patch({ appTheme: "custom", customTheme: { ...custom, ...change } });
  const palette: Palette = { primary: custom.primary, secondary: custom.secondary, canvas: mix(custom.tint, mode === "dark" ? "#000000" : "#ffffff", mode === "dark" ? 0.88 : 0.84), glow: custom.primary, cool: custom.secondary, sky: custom.tint };
  return <section className="settings-section about pane">
    <div className="settings-section__head"><h2>{t("Apparence", "Appearance")}</h2><p>{t("Chaque thème existe en clair et en sombre.", "Every theme comes in light and dark.")}</p></div>
    <div className="theme-gallery" role="group" aria-label={t("Thème de l’application", "Application theme")}>
      {PRESETS.map(p => <ThemeCard key={p.id} id={p.id} name={p.name} palette={p[mode]} dark={mode === "dark"} selected={value.appTheme === p.id} onSelect={appTheme => patch({ appTheme })} />)}
      <ThemeCard id="custom" name={t("Mon thème", "My theme")} palette={palette} dark={mode === "dark"} selected={value.appTheme === "custom"} onSelect={appTheme => patch({ appTheme })} />
    </div>
    {value.appTheme === "custom" && <div className="theme-editor">
      <div className="theme-editor__head"><h3>{t("Mon thème", "My theme")}</h3><div className="theme-editor__actions">
        <label htmlFor="theme-base" className="faint">{t("Partir de", "Start from")}</label>
        <Select id="theme-base" value="" onChange={event => { const p = PRESETS.find(p => p.id === event.target.value); if (p) edit({ primary: p.light.primary, secondary: p.light.secondary, tint: p.light.secondary }); }}>
          <option value="" disabled>{t("Choisir un thème…", "Choose a theme…")}</option>{PRESETS.map(p => <option key={p.id} value={p.id}>{p.name}</option>)}
        </Select>
        <Button type="button" className="secondary" onClick={() => edit(DEFAULT_CUSTOM)}><RotateCcw size={14} />{t("Réinitialiser", "Reset")}</Button>
      </div></div>
      <div className="theme-editor__grid">
        <ColorField label={t("Principale", "Primary")} hint={t("Boutons, session en cours", "Buttons, active session")} value={custom.primary} onChange={primary => edit({ primary })} />
        <ColorField label={t("Secondaire", "Secondary")} hint={t("Liens, sélection", "Links, selection")} value={custom.secondary} onChange={secondary => edit({ secondary })} />
        <ColorField label={t("Teinte du fond", "Background tint")} hint={t("Colore légèrement la fenêtre", "Subtle window tint")} value={custom.tint} onChange={tint => edit({ tint })} />
      </div>
      <RangeField label={t("Verre", "Glass")} left={t("Transparent", "Clear")} right={t("Opaque", "Opaque")} value={custom.glass} onChange={glass => edit({ glass })} />
      <RangeField label={t("Arrondis", "Corners")} left={t("Droits", "Square")} right={t("Très ronds", "Rounded")} value={custom.radius} onChange={radius => edit({ radius })} />
      <div className="setting-row"><span>{t("Taille du texte", "Text size")}</span><div className="segmented" role="group" aria-label={t("Taille du texte", "Text size")}>{(["compact", "normal", "large"] as TextSize[]).map((textSize, i) => <Button key={textSize} type="button" aria-pressed={custom.textSize === textSize} className={custom.textSize === textSize ? "on" : ""} onClick={() => edit({ textSize })}>{[t("Compacte", "Compact"),t("Normale", "Normal"),t("Large", "Large")][i]}</Button>)}</div></div>
    </div>}
    <div className="setting-row"><span>{t("Mode", "Mode")}</span><div className="segmented" role="group" aria-label={t("Mode clair ou sombre", "Light or dark mode")}>{(["system", "light", "dark"] as const).map((theme, i) => <Button type="button" key={theme} aria-pressed={value.theme === theme} className={value.theme === theme ? "on" : ""} onClick={() => patch({ theme })}>{[t("Système", "System"),t("Clair", "Light"),t("Sombre", "Dark")][i]}</Button>)}</div></div>
    <label className="setting-row"><span>{t("Réduire la transparence", "Reduce transparency")}<small className="faint">{t("Surfaces opaques, utile pour plus de contraste.", "Opaque surfaces for greater contrast.")}</small></span><Input type="checkbox" className="switch" checked={value.reduceTransparency} onChange={event => patch({ reduceTransparency: event.target.checked })} /></label>
    <div className="setting-row"><span>{t("Boutons de la fenêtre", "Window controls")}<small className="faint">{t("Pastilles façon macOS ou barre de titre Windows classique.", "macOS traffic lights or a native Windows title bar.")}</small></span><div className="segmented" role="group" aria-label={t("Boutons de la fenêtre", "Window controls")}>{(["mac", "windows"] as const).map(windowControls => <Button key={windowControls} type="button" aria-pressed={value.windowControls === windowControls} className={value.windowControls === windowControls ? "on" : ""} onClick={() => patch({ windowControls })}>{windowControls === "mac" ? "macOS" : "Windows"}</Button>)}</div></div>
  </section>;
}
function previewBackground(p: Palette, dark: boolean) {
  return [
    `radial-gradient(circle at 8% 115%, ${toRgba(p.glow, dark ? 0.55 : 0.6)}, transparent 62%)`,
    `radial-gradient(circle at 100% 0%, ${toRgba(p.cool, dark ? 0.45 : 0.4)}, ${toRgba(p.sky, 0.15)} 35%, transparent 60%)`,
    p.canvas,
  ].join(", ");
}

function ThemeCard({
  id,
  name,
  palette,
  dark,
  selected,
  onSelect,
}: {
  id: ThemeId;
  name: string;
  palette: Palette;
  dark: boolean;
  selected: boolean;
  onSelect: (id: ThemeId) => void;
}) {
  return (
    <Button
      type="button"
      data-theme-card={id}
      className={`theme-card ${selected ? "theme-card--on" : ""}`}
      aria-pressed={selected}
      onClick={() => onSelect(id)}
    >
      <span
        className={`theme-card__preview ${dark ? "is-dark" : ""}`}
        style={{ background: previewBackground(palette, dark) }}
      >
        <span className="tp-side">
          <span className="tp-dot" />
          <span className="tp-nav" />
          <span
            className="tp-nav tp-nav--on"
            style={{ background: toRgba(palette.secondary, 0.22) }}
          />
          <span className="tp-nav" />
        </span>
        <span className="tp-main">
          <span className="tp-title" />
          <span className="tp-card">
            <span
              className="tp-accent"
              style={{ background: palette.primary }}
            />
            <span
              className="tp-line"
              style={{ background: palette.secondary }}
            />
          </span>
        </span>
        {selected && (
          <span
            className="theme-card__check"
            style={{ background: palette.primary }}
          >
            <Check />
          </span>
        )}
      </span>
      <span className="theme-card__name">{name}</span>
    </Button>
  );
}


function ColorField({
  label,
  hint,
  value,
  onChange,
}: {
  label: string;
  hint: string;
  value: string;
  onChange: (v: string) => void;
}) {
  return (
    <label className="color-field" title={hint}>
      <span className="color-field__swatch" style={{ background: value }}>
        <Input
          type="color"
          value={value}
          onChange={(e) => onChange(e.target.value)}
        />
      </span>
      <span className="color-field__text">
        <span className="truncate">{label}</span>
        <small className="faint mono">{value.toUpperCase()}</small>
      </span>
    </label>
  );
}

function RangeField({
  label,
  left,
  right,
  value,
  onChange,
}: {
  label: string;
  left: string;
  right: string;
  value: number;
  onChange: (v: number) => void;
}) {
  return (
    <label className="range-field">
      <span>{label}</span>
      <span className="range-field__track">
        <small className="faint">{left}</small>
        <Input
          type="range"
          min={0}
          max={100}
          value={value}
          onChange={(e) => onChange(Number(e.target.value))}
        />
        <small className="faint">{right}</small>
      </span>
    </label>
  );
}
