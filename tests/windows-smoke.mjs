import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { access, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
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
let restoreAppearance;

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
    const result = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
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

  try {
    await eventually(async () => await evaluate("document.documentElement.style.getPropertyValue('--ember')"));
  } catch (error) {
    console.error("État du démarrage:", await evaluate("({ text: document.body.innerText, accent: document.documentElement.style.getPropertyValue('--accent'), tauri: Boolean(window.__TAURI_INTERNALS__) })"));
    throw error;
  }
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
  assert.ok(await evaluate("Array.from(document.querySelectorAll('main button')).some(button => ['Vérifier les mises à jour', 'Check for updates'].includes(button.textContent))"));
  assert.equal(await evaluate("Boolean(document.querySelector('main input[type=password]'))"), false);
  console.log("Panneau des mises à jour publiques sans jeton vérifié");
  if (process.argv.includes("--updates-current")) {
    try {
      await eventually(async () => await evaluate("Array.from(document.querySelectorAll('main [role=status]')).some(element => /Cykit (est à jour|is up to date)/.test(element.textContent))"), 30000);
    } catch (error) {
      console.error("État updater:", await evaluate("Array.from(document.querySelectorAll('main [role=status]')).map(element => element.textContent)"));
      throw error;
    }
    console.log("Vérification publique de version réussie sans authentification");
  }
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
  const original = await evaluate("window.__TAURI_INTERNALS__.invoke('preferences_read').then(p => p.appearance)");
  restoreAppearance = () => evaluate(`window.__TAURI_INTERNALS__.invoke('appearance_save', { appearance: ${JSON.stringify(original)} })`);
  assert.equal(await evaluate("document.querySelectorAll('[data-theme-card]').length"), 9);
  if (process.argv.includes("--appearance")) {
    const choose = async (group, value) => {
      await evaluate(`(() => { const group = Array.from(document.querySelectorAll('.settings-section [role=group]')).find(e => ${JSON.stringify(group)}.includes(e.getAttribute('aria-label'))); Array.from(group.querySelectorAll('button')).find(b => ${JSON.stringify(value)}.includes(b.textContent)).click(); })()`);
    };
    await choose(["Mode clair ou sombre", "Light or dark mode"], ["Clair", "Light"]);
    await eventually(async () => await evaluate("document.documentElement.dataset.theme === 'light'"));
    const lightInk = await evaluate("getComputedStyle(document.documentElement).getPropertyValue('--ink')");
    for (const id of ["graphite", "horizon", "ocean", "foret", "aurore", "sable", "minuit", "cerise"]) {
      await click(`[data-theme-card='${id}']`);
      await eventually(async () => (await evaluate("document.documentElement.dataset.appTheme")) === id);
    }
    await delay(250);
    if (process.env.Cykit_THEME_IMAGE) await writeFile(`${process.env.Cykit_THEME_IMAGE}-light.png`, Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
    await click("[data-theme-card=custom]");
    assert.equal(await evaluate("document.querySelectorAll('.theme-editor input[type=color]').length"), 3);
    await evaluate(`(() => { const field = document.querySelector('.range-field input'); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(field, '100'); field.dispatchEvent(new Event('input', { bubbles: true })); field.dispatchEvent(new Event('change', { bubbles: true })); })()`);
    await eventually(async () => await evaluate("document.documentElement.style.getPropertyValue('--glass-thick') === 'rgba(255, 255, 255, 1)'"));
    await choose(["Taille du texte", "Text size"], ["Large"]);
    await eventually(async () => await evaluate("getComputedStyle(document.documentElement).getPropertyValue('--fs-md').trim() === '15px'"));
    await evaluate("document.querySelector('.theme-gallery').closest('section').querySelector('.switch').click()");
    await eventually(async () => await evaluate("document.documentElement.dataset.transparency === 'reduced' && document.documentElement.style.getPropertyValue('--glass-thick') === ''"));
    await choose(["Mode clair ou sombre", "Light or dark mode"], ["Système", "System"]);
    await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: "dark" }] });
    await eventually(async () => await evaluate("document.documentElement.dataset.theme === 'dark'"));
    assert.notEqual(await evaluate("getComputedStyle(document.documentElement).getPropertyValue('--ink')"), lightInk);
    await choose(["Boutons de la fenêtre", "Window controls"], ["Windows"]);
    await eventually(async () => await evaluate("document.documentElement.dataset.controls === 'windows' && getComputedStyle(document.querySelector('.traffic')).display === 'none'"));
    await choose(["Boutons de la fenêtre", "Window controls"], ["macOS"]);
    await eventually(async () => await evaluate("document.documentElement.dataset.controls === 'mac'"));
    if (process.env.Cykit_THEME_IMAGE) await writeFile(`${process.env.Cykit_THEME_IMAGE}-custom.png`, Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
    await click("[data-theme-card=ocean]");
    await eventually(async () => await evaluate("document.documentElement.style.getPropertyValue('--fs-md') === '' && document.documentElement.style.getPropertyValue('--r-window') === ''"));
    await eventually(async () => await evaluate("window.__TAURI_INTERNALS__.invoke('preferences_read').then(p => p.appearance.appTheme === 'ocean')"));
    await evaluate("window.__TAURI_INTERNALS__.invoke('backup_create')");
    assert.ok((await evaluate("window.__TAURI_INTERNALS__.invoke('backup_list')")).length > 0);
    assert.equal(await evaluate("window.__TAURI_INTERNALS__.invoke('backup_restore', { fileName: '../cykit.sqlite3', confirmed: true }).then(() => false, () => true)"), true);
    console.log("Thèmes clair/sombre/système, éditeur, transparence, contrôles et sauvegardes vérifiés");
  }
  const nextTheme = original.appTheme === "ocean" ? "foret" : "ocean";
  await click(`[data-theme-card='${nextTheme}']`);
  await eventually(async () => (await evaluate("document.documentElement.dataset.appTheme")) === nextTheme);
  await eventually(async () => (await evaluate("window.__TAURI_INTERNALS__.invoke('preferences_read').then(p => p.appearance.appTheme)")) === nextTheme);
  await eventually(async () => await evaluate("Array.from(document.querySelectorAll('.settings [role=status]')).some(element => /Apparence enregistrée|Appearance saved/.test(element.textContent))"));
  await click("nav a[href='#accueil']");
  await expectHeading("Tout commence ici.", "It starts here.");
  await eventually(async () => (await evaluate("document.documentElement.dataset.appTheme")) === nextTheme);
  await restoreAppearance();
  console.log("Galerie Worket et enregistrement automatique du thème vérifiés");
  if (process.argv.includes("--toolkit")) {
    await click("nav a[href='#outils']");
    await eventually(async () => (await evaluate("document.querySelectorAll('.toolkit-grid article').length")) >= 75, 45000);
    const catalog = await evaluate("window.__TAURI_INTERNALS__.invoke('toolbox_catalog')");
    assert.equal(new Set(catalog.map(t => t.id)).size, catalog.length);
    for (const id of ["nmap","burpsuite","sherlock","hashcat","ghidra","wsl"]) assert.ok(catalog.some(t => t.id === id), id);
    await evaluate(`(() => { const input=document.querySelector('.toolkit-toolbar input'); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(input,'Wireshark'); input.dispatchEvent(new Event('input',{bubbles:true})); })()`);
    await eventually(async () => (await evaluate("document.querySelectorAll('.toolkit-grid article').length")) === 1);
    await evaluate("document.querySelector('.toolkit-grid article button:not(.tool-favorite)').click()");
    await eventually(async () => await evaluate("document.querySelector('dialog.toolkit-dialog').open"));
    assert.ok(await evaluate("document.querySelector('dialog.toolkit-dialog').textContent.includes('Wireshark')"));
    await evaluate("document.querySelector('dialog.toolkit-dialog').close()");
    const favoriteBefore = await evaluate("window.__TAURI_INTERNALS__.invoke('toolbox_favorites')");
    await evaluate("document.querySelector('.tool-favorite').click()");
    await eventually(async () => (await evaluate("window.__TAURI_INTERNALS__.invoke('toolbox_favorites').then(f=>f.includes('wireshark'))")) !== favoriteBefore.includes("wireshark"));
    await evaluate(`window.__TAURI_INTERNALS__.invoke('tool_favorite',{id:'wireshark',favorite:${favoriteBefore.includes("wireshark")}})`);
    await evaluate(`(() => { const input=document.querySelector('.toolkit-toolbar input'); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(input,''); input.dispatchEvent(new Event('input',{bubbles:true})); const select=Array.from(document.querySelectorAll('.toolkit label')).find(l=>l.textContent.startsWith('Catégorie')).querySelector('select'); select.value='network'; select.dispatchEvent(new Event('change',{bubbles:true})); })()`);
    await eventually(async () => (await evaluate("document.querySelectorAll('.toolkit-grid article').length")) === catalog.filter(t=>t.category==='network').length);
    if (process.env.Cykit_THEME_IMAGE) await writeFile(`${process.env.Cykit_THEME_IMAGE}-catalog.png`, Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
    await send("Emulation.setDeviceMetricsOverride",{width:650,height:720,deviceScaleFactor:1,mobile:false});
    assert.ok(await evaluate("document.querySelector('.toolkit-grid').scrollWidth <= document.querySelector('.toolkit-grid').clientWidth + 1"));
    await send("Emulation.clearDeviceMetricsOverride");
    const detected = await evaluate("window.__TAURI_INTERNALS__.invoke('toolbox_detect',{environment:'local',id:'windows-powershell'})");
    assert.equal(detected[0].installed,true);
    assert.ok(detected[0].version);
    const protectedCalls = [
      "installation_start',{id:'nmap',environment:'local',action:'install',manager:'auto',confirmed:false}",
      "toolbox_plan',{id:'nmap; injected',environment:'local',action:'install',manager:'auto'}",
      "wsl_execute',{action:'distro-delete',environment:'local',confirmed:false,typedName:''}",
      "toolbox_detect',{environment:'local',id:'../arbitrary'}",
    ];
    for (const call of protectedCalls) assert.equal(await evaluate(`window.__TAURI_INTERNALS__.invoke('${call}).then(()=>false,()=>true)`),true);
    const settings = await evaluate("window.__TAURI_INTERNALS__.invoke('environment_settings',{settings:null})");
    const terminal = await evaluate("window.__TAURI_INTERNALS__.invoke('execution_terminal',{environment:'local',cwd:'',tool:null,terminal:'cmd'})");
    try {
      await evaluate(`window.__TAURI_INTERNALS__.invoke('terminal_write',{id:${terminal},data:[27,91,49,59,49,82]})`);
      await evaluate(`window.__TAURI_INTERNALS__.invoke('terminal_write',{id:${terminal},data:${JSON.stringify([...Buffer.from("echo Cykit_TOOLKIT_SMOKE\r\n")])}})`);
      let output="";
      try { await eventually(async () => { const data=await evaluate(`window.__TAURI_INTERNALS__.invoke('terminal_read',{id:${terminal}})`); output+=Buffer.from(data.data).toString(); return output.includes("Cykit_TOOLKIT_SMOKE"); }); }
      catch(error) { console.error("Sortie PTY:",output); throw error; }
      await evaluate(`window.__TAURI_INTERNALS__.invoke('terminal_resize',{id:${terminal},cols:100,rows:30})`);
    } finally { await evaluate(`window.__TAURI_INTERNALS__.invoke('terminal_close',{id:${terminal}})`); }
    await click("nav a[href='#environnements']");
    await eventually(async () => await evaluate("document.querySelector('.toolkit h1').innerText === 'Environnements Linux'"));
    assert.ok(await evaluate("document.querySelector('.toolkit').textContent.includes('WSL2 et Kali Linux')"));
    assert.equal(await evaluate(`window.__TAURI_INTERNALS__.invoke('environment_settings',{settings:{...${JSON.stringify(settings)},variables:{'INVALID;KEY':'x'}}}).then(()=>false,()=>true)`),true);
    if (process.argv.includes("--wsl")) {
      const inventory=await evaluate("window.__TAURI_INTERNALS__.invoke('environment_inventory')");
      const distro=inventory.environments.find(e=>e.id.startsWith("wsl:") && e.name.toLowerCase().includes("kali"));
      assert.ok(distro,"Une distribution Kali existante est nécessaire pour --wsl");
      const env=JSON.stringify(distro.id);
      const detection=await evaluate(`window.__TAURI_INTERNALS__.invoke('toolbox_detect',{environment:${env},id:'python3'})`);
      assert.equal(detection[0].installed,true);
      const aptPlan=await evaluate(`window.__TAURI_INTERNALS__.invoke('toolbox_plan',{id:'nmap',environment:${env},action:'install',manager:'apt'})`);
      assert.equal(aptPlan.manager,"apt");
      assert.ok(aptPlan.args.includes("nmap"));
      const converted=await evaluate(`window.__TAURI_INTERNALS__.invoke('environment_path',{id:${env},path:'C:\\\\Users'})`);
      assert.ok(converted.startsWith("/mnt/c/"),converted);
      const id=await evaluate(`window.__TAURI_INTERNALS__.invoke('execution_terminal',{environment:${env},cwd:'/tmp',tool:null,terminal:'system'})`);
      try {
        await evaluate(`window.__TAURI_INTERNALS__.invoke('terminal_write',{id:${id},data:${JSON.stringify([...Buffer.from("\x1b[1;1Rprintf 'Cykit_WSL_NATIVE\\n'; pwd; uname -s\n")])}})`);
        let output="";
        await eventually(async()=>{ const data=await evaluate(`window.__TAURI_INTERNALS__.invoke('terminal_read',{id:${id}})`); output+=Buffer.from(data.data).toString(); return output.includes("Cykit_WSL_NATIVE")&&output.includes("/tmp")&&output.includes("Linux"); },25000);
      } finally { await evaluate(`window.__TAURI_INTERNALS__.invoke('terminal_close',{id:${id}})`); }
      assert.equal(await evaluate(`window.__TAURI_INTERNALS__.invoke('wsl_execute',{action:'distro-delete',environment:${env},confirmed:true,typedName:'NOT_THE_DISTRIBUTION'}).then(()=>false,()=>true)`),true);
      console.log(`Kali WSL${distro.version} existant : détection Python, conversion de chemins, shell Linux PTY dans /tmp et protection de suppression vérifiés sans installation`);
    }
    await click("nav a[href='#installations']");
    assert.ok(Array.isArray(await evaluate("window.__TAURI_INTERNALS__.invoke('installation_list')")));
    if (process.env.Cykit_THEME_IMAGE) await writeFile(`${process.env.Cykit_THEME_IMAGE}-toolbox.png`, Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
    console.log(`Toolbox ${catalog.length} outils, filtres, favoris, version réelle, terminal PTY, protections IPC et pages WSL/installations vérifiés`);
  }
  const fullscreen = ".traffic-fullscreen";
  if (process.argv.includes('--ui')) {
    await click("nav a[href='#reglages']");
    await click('[data-theme-card=cerise]');
    await evaluate("Array.from(document.querySelectorAll('.segmented button')).find(e => e.textContent === 'Sombre' || e.textContent === 'Dark').click()");
    for (const route of ['accueil', 'espaces', 'outils', 'environnements', 'installations', 'assistant', 'reglages', 'a-propos']) {
      await click(`nav a[href='#${route}']`);
      await delay(350);
      if (route === 'outils') await eventually(async () => await evaluate("document.querySelectorAll('.tool-card').length > 0"), 60000);
      if (route === 'assistant') await eventually(async () => await evaluate("document.querySelector('.assistant-context select')?.options.length > 0"), 60000);
      assert.equal(await evaluate(`Array.from(document.querySelectorAll('button,input,textarea')).filter(e => e.getClientRects().length && !e.closest('[hidden]') && !e.className.includes('ui-') && !e.closest('.xterm')).length`), 0, `Shared controls on ${route}`);
      await writeFile(join(profile, `${route}.png`), Buffer.from((await send('Page.captureScreenshot', {format:'png'})).data, 'base64'));
      if (process.env.Cykit_THEME_IMAGE) await writeFile(`${process.env.Cykit_THEME_IMAGE}-${route}.png`, Buffer.from((await send('Page.captureScreenshot', {format:'png'})).data, 'base64'));
      const count = await evaluate("document.querySelectorAll('main dialog').length");
      for (let i=0; i<count; i++) {
        await evaluate(`document.querySelectorAll('main dialog')[${i}].showModal()`);
        await delay(80);
        if (process.env.Cykit_THEME_IMAGE) await writeFile(`${process.env.Cykit_THEME_IMAGE}-${route}-dialog-${i}.png`, Buffer.from((await send('Page.captureScreenshot', {format:'png'})).data, 'base64'));
        await evaluate(`document.querySelectorAll('main dialog')[${i}].close()`);
      }
    }
    await click("nav a[href='#assistant']");
    await click('.assistant-context .ui-select-trigger');
    assert.ok(await evaluate("Boolean(document.querySelector('[role=listbox]'))"));
    await send('Input.dispatchKeyEvent', {type:'keyDown', key:'End', code:'End', windowsVirtualKeyCode:35});
    await send('Input.dispatchKeyEvent', {type:'keyDown', key:'Enter', code:'Enter', windowsVirtualKeyCode:13});
    assert.equal(await evaluate("Boolean(document.querySelector('[role=listbox]'))"), false);
    assert.ok(await evaluate("(() => {const s=document.querySelector('.assistant-context select'); return s.value === s.options[s.options.length-1].value;})()"), 'Select preserves the controlled React change handler');
    await click('.assistant-suggestions button');
    assert.ok(await evaluate("document.querySelector('#assistant-message').value.length > 0"));
    assert.equal(await evaluate("getComputedStyle(document.querySelector('#assistant-message')).backgroundColor"), 'rgba(0, 0, 0, 0)');
    await send('Emulation.setDeviceMetricsOverride', {width:800,height:700,deviceScaleFactor:1,mobile:false});
    await delay(150);
    assert.ok(await evaluate("document.documentElement.scrollWidth <= innerWidth"), 'No horizontal page overflow at 800px');
    if (process.env.Cykit_THEME_IMAGE) await writeFile(`${process.env.Cykit_THEME_IMAGE}-assistant-compact.png`, Buffer.from((await send('Page.captureScreenshot', {format:'png'})).data, 'base64'));
    await send('Emulation.clearDeviceMetricsOverride');
    console.log('UI : huit pages, composants partagés, sélecteur clavier et composer vérifiés');
  }
  if (process.argv.includes("--assistant")) {
    await click("nav a[href='#assistant']");
    await expectHeading("Assistant", "Assistant");
    assert.ok(Array.isArray(await evaluate("window.__TAURI_INTERNALS__.invoke('assistant_history',{id:null,delete:false})")));
    assert.equal(await evaluate("window.__TAURI_INTERNALS__.invoke('assistant_send',{id:null,text:'',environment:'local',session:null}).then(()=>false,()=>true)"),true);
    assert.equal(await evaluate("window.__TAURI_INTERNALS__.invoke('assistant_confirm',{actionId:-1,confirmed:true}).then(()=>false,()=>true)"),true);
    assert.equal(await evaluate("document.querySelectorAll('.assistant-suggestions button').length"),6);
    await click("nav a[href='#reglages']");
    await eventually(async()=>await evaluate("Boolean(document.querySelector('.assistant-settings input[type=password]'))"));
    assert.equal(await evaluate("window.__TAURI_INTERNALS__.invoke('assistant_key',{key:'invalid',delete:false}).then(()=>false,()=>true)"),true);
    console.log("Assistant : navigation, suggestions, stockage, validation des messages/actions et réglages masqués vérifiés sans appel Groq ni modification de clé");
  }
  await click(fullscreen);
  await eventually(async () => (await evaluate("document.querySelector('.traffic-fullscreen').getAttribute('aria-pressed')")) === "true");
  await click(fullscreen);
  await eventually(async () => (await evaluate("document.querySelector('.traffic-fullscreen').getAttribute('aria-pressed')")) === "false");
  console.log("Bascule plein écran vérifiée");

  const closed = once(child, "exit", { signal: AbortSignal.timeout(8000) });
  await evaluate("void setTimeout(() => document.querySelector('.traffic-close').click(), 100)");
  const [exitCode] = await closed;
  assert.equal(exitCode, 0);
  console.log("Fermeture de la fenêtre vérifiée");
} finally {
  if (restoreAppearance && ws?.readyState === WebSocket.OPEN) await restoreAppearance().catch(() => {});
  ws?.close();
  if (child.exitCode === null && child.pid) {
    const exit = once(child, "exit");
    child.kill();
    await exit;
  }
  await rm(profile, { recursive: true, force: true, maxRetries: 8, retryDelay: 200 });
}
