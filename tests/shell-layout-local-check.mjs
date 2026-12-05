import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import { access, mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

assert.equal(process.platform, "win32", "Ce test utilise Microsoft WebView2.");
const executable = resolve(process.argv[2] ?? "src-tauri/target/release/cykit.exe");
await access(executable);
const tempRoot = resolve(tmpdir());
const profile = await mkdtemp(join(tempRoot, "cykit-smoke-"));
assert.equal(dirname(profile), tempRoot);
assert.ok(basename(profile).startsWith("cykit-smoke-"));
const child = spawn(executable, {
  env: {
    ...process.env,
    WEBVIEW2_USER_DATA_FOLDER: profile,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-port=0 --remote-debugging-address=127.0.0.1",
  },
  stdio: "ignore",
});
let ws;

async function eventually(check, timeout = 15_000) {
  const end = Date.now() + timeout;
  let error;
  do {
    try {
      const result = await check();
      if (result) return result;
    } catch (failure) {
      error = failure;
    }
    await delay(120);
  } while (Date.now() < end);
  throw new Error("État attendu absent dans la WebView", { cause: error });
}

try {
  await once(child, "spawn");
  const target = await eventually(async () => {
    assert.equal(child.exitCode, null, "Cykit s’est arrêté au démarrage.");
    const portFile = await readFile(join(profile, "EBWebView", "DevToolsActivePort"), "utf8")
      .catch(() => readFile(join(profile, "DevToolsActivePort"), "utf8"));
    const port = Number(portFile.split(/\r?\n/, 1)[0]);
    assert.ok(port > 0 && port <= 65535);
    const response = await fetch(`http://127.0.0.1:${port}/json/list`, { signal: AbortSignal.timeout(1000) });
    return (await response.json()).find(({ type, url }) => type === "page" && /^https?:\/\/tauri\.localhost\//.test(url));
  });
  const endpoint = new URL(target.webSocketDebuggerUrl);
  assert.equal(endpoint.hostname, "127.0.0.1");
  ws = new WebSocket(endpoint);
  await once(ws, "open");
  let nextId = 0;
  const pending = new Map();
  ws.addEventListener("message", ({ data }) => {
    const message = JSON.parse(data);
    pending.get(message.id)?.(message);
  });

  async function send(method, params = {}) {
    const id = ++nextId;
    return new Promise((resolveResponse, rejectResponse) => {
      const timeout = setTimeout(() => {
        pending.delete(id);
        rejectResponse(new Error(`Délai dépassé pour ${method}`));
      }, 4000);
      pending.set(id, ({ result, error }) => {
        clearTimeout(timeout);
        pending.delete(id);
        if (error) rejectResponse(new Error(error.message));
        else resolveResponse(result);
      });
      ws.send(JSON.stringify({ id, method, params }));
    });
  }

  async function evaluate(expression) {
    const result = await send("Runtime.evaluate", { expression, returnByValue: true });
    assert.ok(!result.exceptionDetails, result.exceptionDetails?.text);
    return result.result.value;
  }

  async function click(selector) {
    await evaluate(`(() => {
      const link = document.querySelector(${JSON.stringify(selector)});
      link.focus();
      link.click();
    })()`);
  }

  await eventually(async () => await evaluate("document.documentElement.style.getPropertyValue('--accent')"));
  const english = await evaluate("document.documentElement.lang === 'en'");
  async function expectHeading(french, translation) {
    const heading = english ? translation : french;
    await eventually(async () => (await evaluate("Array.from(document.querySelectorAll('main h1')).find(element => element.getClientRects().length)?.innerText")) === heading);
    console.log(`Écran vérifié : ${heading}`);
  }

  await expectHeading("Tout commence ici.", "It starts here.");
  await click("main a[href='#espaces']");
  await expectHeading("Capture the Flag", "Capture the Flag");
  assert.equal(await evaluate("document.querySelector('nav [aria-current=page]').getAttribute('href')"), "#espaces");
  await click("nav a[href='#a-propos']");
  await expectHeading("À propos", "About");
  const { version } = JSON.parse(await readFile(new URL("../package.json", import.meta.url), "utf8"));
  await eventually(async () => (await evaluate("document.querySelector('.about dd')?.textContent")) === `v${version}`);
  console.log(`Version native vérifiée : v${version}`);
  await click(".search-trigger");
  await eventually(async () => await evaluate("document.querySelector('dialog:has(.search-input)').open"));
  await evaluate(`(() => {
    const input = document.querySelector("dialog:has(.search-input) input");
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(input, "CTF");
    input.dispatchEvent(new Event("input", { bubbles: true }));
  })()`);
  await eventually(async () => (await evaluate("document.querySelectorAll('dialog:has(.search-input) li').length")) === 1);
  await click("dialog a[href='#espaces']");
  await expectHeading("Capture the Flag", "Capture the Flag");
  assert.equal(await evaluate("document.querySelector('dialog:has(.search-input)').open"), false);
  console.log("Filtrage et navigation dans la recherche vérifiés");

  await click("nav a[href='#accueil']");
  await expectHeading("Tout commence ici.", "It starts here.");
  await click("nav a[href='#reglages']");
  await expectHeading("Réglages", "Settings");
  const initialAccent = await evaluate("document.querySelector('.color-custom input[type=text]').value");
  await click(initialAccent === "#64C99B" ? ".swatch-purple" : ".swatch-green");
  await eventually(async () => (await evaluate("document.documentElement.style.getPropertyValue('--accent')")) !== initialAccent);
  await click("nav a[href='#accueil']");
  await expectHeading("Tout commence ici.", "It starts here.");
  await eventually(async () => (await evaluate("document.documentElement.style.getPropertyValue('--accent')")) === initialAccent);
  console.log("Lecture des réglages et aperçu temporaire vérifiés");
  const fullscreen = ".traffic-fullscreen";
  await click(fullscreen);
  await eventually(async () => (await evaluate("document.querySelector('.traffic-fullscreen').getAttribute('aria-pressed')")) === "true");
  await click(fullscreen);
  await eventually(async () => (await evaluate("document.querySelector('.traffic-fullscreen').getAttribute('aria-pressed')")) === "false");
  console.log("Bascule plein écran vérifiée");


  await click("nav a[href='#espaces']");
  const testTitle = process.env.Cykit_LAYOUT_TITLE ?? "Session disposition Cykit";
  if (process.env.Cykit_LAYOUT_PHASE === "create") {
    await click("main .primary");
    await eventually(async () => await evaluate("Boolean(document.querySelector('main input'))"));
    await evaluate(`(() => {
      const field = document.querySelector("main input");
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(field, ${JSON.stringify(testTitle)});
      field.dispatchEvent(new Event("input", { bubbles: true }));
    })()`);
    await evaluate("Array.from(document.querySelectorAll('main button')).find(b => b.textContent === 'Enregistrer').click()");
    await eventually(async () => await evaluate(`Array.from(document.querySelectorAll('main button')).some(b => b.textContent === ${JSON.stringify(testTitle)})`));
    await eventually(async () => await evaluate("Array.from(document.querySelectorAll('button')).some(b => b.textContent === 'Nouveau terminal' && !b.disabled)"));
    await evaluate("Array.from(document.querySelectorAll('button')).find(b => b.textContent === 'Nouveau terminal').click()");
    await eventually(async () => (await evaluate("document.querySelectorAll('.terminal-window').length")) === 1);
    await eventually(async () => await evaluate("Array.from(document.querySelectorAll('button')).some(b => b.textContent === 'Nouveau terminal' && !b.disabled)"));
    await evaluate(`(() => {
      const select = document.querySelector('.terminal-shell select');
      Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set.call(select, 'cmd');
      select.dispatchEvent(new Event('change', { bubbles: true }));
    })()`);
    await evaluate("Array.from(document.querySelectorAll('button')).find(b => b.textContent === 'Nouveau terminal').click()");
    await eventually(async () => (await evaluate("document.querySelectorAll('.terminal-window').length")) === 2);
    await evaluate("Array.from(document.querySelectorAll('button')).find(b => b.textContent === 'Superposer').click()");
    await evaluate("document.querySelectorAll('.terminal-window')[1].style.width = '430px'");
    await delay(2000);
    assert.equal(await evaluate("document.querySelectorAll('.terminal-window')[1].style.left"), "36px");
    assert.equal(await evaluate("document.querySelectorAll('.terminal-window')[1].style.width"), "430px");
    assert.ok(await evaluate("document.querySelectorAll('.terminal-header strong')[1].textContent.startsWith('CMD')"));
    console.log("PowerShell et CMD créés, disposition enregistrée.");
  } else {
    await eventually(async () => await evaluate(`Array.from(document.querySelectorAll('main button')).some(b => b.textContent === ${JSON.stringify(testTitle)})`));
    await evaluate(`Array.from(document.querySelectorAll('main button')).find(b => b.textContent === ${JSON.stringify(testTitle)}).click()`);
    await eventually(async () => (await evaluate("document.querySelectorAll('.terminal-window').length")) === 2, 20000);
    assert.equal(await evaluate("document.querySelectorAll('.terminal-window')[1].style.left"), "36px");
    assert.equal(await evaluate("document.querySelectorAll('.terminal-window')[1].style.width"), "430px");
    assert.ok(await evaluate("document.querySelectorAll('.terminal-header strong')[0].textContent.startsWith('PowerShell')"));
    assert.ok(await evaluate("document.querySelectorAll('.terminal-header strong')[1].textContent.startsWith('CMD')"));
    console.log("PowerShell et CMD restaurés après redémarrage.");
    await evaluate("document.querySelectorAll('.terminal-header button')[0].click()");
    await eventually(async () => await evaluate("Boolean(document.querySelector('dialog[open]'))"));
    await evaluate("document.querySelector('dialog[open] .primary').click()");
    await eventually(async () => (await evaluate("document.querySelectorAll('.terminal-window').length")) === 1);
    await evaluate("document.querySelectorAll('.terminal-header button')[0].click()");
    await eventually(async () => await evaluate("Boolean(document.querySelector('dialog[open]'))"));
    await evaluate("document.querySelector('dialog[open] .primary').click()");
    await eventually(async () => (await evaluate("document.querySelectorAll('.terminal-window').length")) === 0);
    await delay(600);
  }
  let shellIds = [];
  if (process.env.Cykit_LAYOUT_PHASE === "create") {
    const script = `Get-CimInstance Win32_Process -Filter 'ParentProcessId = ${child.pid}' | Where-Object { $_.Name -in @('powershell.exe','cmd.exe') } | Select-Object -ExpandProperty ProcessId`;
    shellIds = execFileSync("powershell.exe", ["-NoProfile", "-Command", script], { encoding: "utf8" }).trim().split(/\s+/).filter(Boolean).map(Number);
    assert.ok(shellIds.length >= 2, "Les processus des terminaux ne sont pas détectés.");
  }
  const closed = once(child, "exit", { signal: AbortSignal.timeout(8000) });
  await evaluate("document.querySelector('.traffic-close').click()");
  if (process.env.Cykit_LAYOUT_PHASE === "create") {
    await eventually(async () => await evaluate("Boolean(document.querySelector('dialog[open]'))"));
    await evaluate("document.querySelector('dialog[open] .secondary').click()");
    await eventually(async () => await evaluate("!document.querySelector('dialog[open]')"));
    assert.equal(await evaluate("document.querySelectorAll('.terminal-window').length"), 2);
    console.log("Annulation de la fermeture vérifiée.");
    await evaluate("document.querySelector('.traffic-close').click()");
    await eventually(async () => await evaluate("Boolean(document.querySelector('dialog[open]'))"));
    await evaluate("document.querySelector('dialog[open] .primary').click()");
  }
  const [exitCode] = await closed;
  assert.equal(exitCode, 0);
  console.log("Fermeture de la fenêtre vérifiée");
  if (shellIds.length) {
    await eventually(async () => shellIds.every((pid) => {
      try { process.kill(pid, 0); return false; } catch { return true; }
    }), 10000);
    console.log("Fermeture des processus de terminaux vérifiée.");
  }
} finally {
  ws?.close();
  if (child.exitCode === null && child.pid) {
    const exit = once(child, "exit");
    child.kill();
    await exit;
  }
  await rm(profile, { recursive: true, force: true, maxRetries: 8, retryDelay: 200 });
}
