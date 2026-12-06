import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { themeVars, THEME_VAR_NAMES, type Mode } from "./themes.ts";
import type { Appearance } from "./preferences.ts";
import { accentInk } from "./preferences.ts";

export function useAppearance(appearance: Appearance | undefined) {
  const [systemDark, setSystemDark] = useState(() => matchMedia("(prefers-color-scheme: dark)").matches);
  const [windowError, setWindowError] = useState(false);
  const mode: Mode = !appearance || appearance.theme === "system" ? (systemDark ? "dark" : "light") : appearance.theme;
  useEffect(() => {
    const query = matchMedia("(prefers-color-scheme: dark)");
    const change = (event: MediaQueryListEvent) => setSystemDark(event.matches);
    query.addEventListener("change", change);
    return () => query.removeEventListener("change", change);
  }, []);
  useEffect(() => {
    if (!appearance) return;
    const root = document.documentElement;
    root.dataset.theme = mode;
    root.dataset.appTheme = appearance.appTheme;
    root.dataset.transparency = appearance.reduceTransparency ? "reduced" : "normal";
    const vars = themeVars(appearance.appTheme, mode, appearance.customTheme);
    if (appearance.reduceTransparency) for (const name of ["--glass-thin", "--glass-regular", "--glass-thick"]) delete vars[name];
    for (const name of THEME_VAR_NAMES) if (!(name in vars)) root.style.removeProperty(name);
    for (const [name, value] of Object.entries(vars)) root.style.setProperty(name, value);
    root.style.setProperty("--accent-ink", accentInk(vars["--ember"]));
    window.dispatchEvent(new Event("cykit-appearance-changed"));
  }, [appearance, mode]);
  useEffect(() => {
    if (!appearance) return;
    let active = true;
    getCurrentWindow().setDecorations(appearance.windowControls === "windows").then(() => {
      if (active) { document.documentElement.dataset.controls = appearance.windowControls; setWindowError(false); }
    }).catch(() => { if (active) setWindowError(true); });
    return () => { active = false; };
  }, [appearance?.windowControls]);
  return { mode, windowError };
}
