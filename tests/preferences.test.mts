import assert from "node:assert/strict";
import { test } from "node:test";
import { accentInk, validAccent } from "../src/preferences.ts";

test("la couleur personnalisée accepte uniquement six chiffres hexadécimaux", () => {
  assert.ok(validAccent.test("#FF00aa"));
  assert.ok(!validAccent.test("#FFF"));
  assert.ok(!validAccent.test("#ff00aa "));
});

test("le texte de l’accent reste lisible sur les deux extrêmes", () => {
  assert.equal(accentInk("#000000"), "#ffffff");
  assert.equal(accentInk("#FFFFFF"), "#000000");
});
