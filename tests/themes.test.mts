import assert from "node:assert/strict";
import { test } from "node:test";
import { PRESETS, DEFAULT_CUSTOM, THEME_VAR_NAMES, themeVars, parseCustomTheme } from "../src/themes.ts";

test("les huit palettes Worket possèdent des variantes claire et sombre", () => {
  assert.deepEqual(PRESETS.map(p => p.id), ["graphite", "horizon", "ocean", "foret", "aurore", "sable", "minuit", "cerise"]);
  for (const preset of PRESETS) for (const mode of ["light", "dark"] as const) {
    for (const color of Object.values(preset[mode])) assert.match(color, /^#[0-9a-f]{6}$/i);
    const vars = themeVars(preset.id, mode, null);
    assert.equal(vars["--ember"], preset[mode].primary);
    assert.equal(vars["--lagoon"], preset[mode].secondary);
    assert.equal(vars["--canvas"], preset[mode].canvas);
  }
});

test("le thème personnalisé contrôle verre, arrondis et taille puis peut revenir à un préréglage", () => {
  const vars = themeVars("custom", "light", { ...DEFAULT_CUSTOM, glass: 100, radius: 0, textSize: "large" });
  assert.equal(vars["--glass-thick"], "rgba(255, 255, 255, 1)");
  assert.equal(vars["--r-panel"], "6px");
  assert.equal(vars["--fs-md"], "15px");
  const preset = themeVars("graphite", "dark", null);
  for (const name of ["--glass-thick", "--r-panel", "--fs-md"]) {
    assert.ok(THEME_VAR_NAMES.includes(name));
    assert.equal(preset[name], undefined);
  }
});

test("les données personnalisées invalides reviennent à des valeurs sûres", () => {
  assert.deepEqual(parseCustomTheme("broken"), DEFAULT_CUSTOM);
  const custom = parseCustomTheme(JSON.stringify({ primary: "url(unsafe)", glass: 1000, radius: -10, textSize: "bad" }));
  assert.equal(custom.primary, DEFAULT_CUSTOM.primary);
  assert.equal(custom.glass, 100);
  assert.equal(custom.radius, 0);
  assert.equal(custom.textSize, "normal");
});
