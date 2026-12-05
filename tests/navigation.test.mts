import assert from "node:assert/strict";
import { test } from "node:test";
import { routeFromHash, routes } from "../src/navigation.ts";

test("les destinations de la navigation sont accessibles", () => {
  for (const route of routes) {
    assert.equal(routeFromHash(`#${route}`), route);
  }
});

test("une adresse vide ou inconnue revient à l’accueil", () => {
  for (const hash of ["", "#inconnue", "#espaces?token=example", "#%E0%A4%A"]) {
    assert.equal(routeFromHash(hash), "accueil");
  }
});
