import { Button, Input } from "./ui.tsx";
import "@fontsource-variable/bricolage-grotesque";
import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { Bot, ChevronRight, ExternalLink, FolderKanban, Home as HomeIcon, Info, Search, Settings, Wrench, Server, Package } from "lucide-react";
import { StrictMode, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { copy, type Copy } from "./copy.ts";
import { ToolkitHub } from "./ToolkitHub.tsx";
import { Dashboard } from "./Dashboard.tsx";
import { routeFromHash, routes, type Route } from "./navigation.ts";
import { type Appearance, type Preferences } from "./preferences.ts";
import { useAppearance } from "./useAppearance.ts";
import { PreferencesPage } from "./PreferencesPage.tsx";
import { Sessions } from "./Sessions.tsx";
import { WindowControls } from "./WindowControls.tsx";
import "./style.css";
import "./theme-settings.css";
import { Updates } from "./Updates.tsx";
import { Assistant } from "./Assistant.tsx";

const icons = { accueil: HomeIcon, espaces: FolderKanban, outils: Wrench, environnements: Server, installations: Package, assistant: Bot, "a-propos": Info, reglages: Settings };

function App() {
  const [route, setRoute] = useState<Route>(() => routeFromHash(location.hash));
  const [version, setVersion] = useState<string>();
  const [preferences, setPreferences] = useState<Preferences>();
  const [loadError, setLoadError] = useState(false);
  const [preview, setPreview] = useState<Appearance>();
  const content = useRef<HTMLElement>(null);
  const locale = preferences?.locale ?? "fr";
  const labels = copy[locale];
  const { mode, windowError } = useAppearance(preview ?? preferences?.appearance);
  const [backgroundNotices, setBackgroundNotices] = useState<string[]>([]);

  useEffect(() => {
    if (!preferences) return;
    let active = true;
    let pending = false;
    const poll = async () => {
      if (pending) return;
      pending = true;
      try {
        const sessions = await invoke<{ id: number; runningSince: number | null }[]>("session_list");
        for (const session of sessions) {
          if (session.runningSince === null) continue;
          const state = await invoke<{ alerts: string[] }>("timer_checkpoint", { id: session.id, action: "tick", duration: null });
          if (active && preferences?.notifications) {
            const messages: Record<string, string> = { half: labels.halfway, "15": labels.remaining15, "5": labels.remaining5, "30": labels.remaining30 };
            setBackgroundNotices((items) => [...items, ...state.alerts.map((alert) => messages[alert]).filter(Boolean)]);
          }
        }
      } catch {
        if (active) setLoadError(true);
      } finally {
        pending = false;
      }
    };
    void poll();
    const interval = window.setInterval(() => void poll(), 1000);
    return () => { active = false; window.clearInterval(interval); };
  }, [preferences?.notifications, labels]);

  useEffect(() => {
    const navigate = () => {
      setRoute(routeFromHash(location.hash));
      setPreview(undefined);
      content.current?.focus();
    };
    window.addEventListener("hashchange", navigate);
    return () => window.removeEventListener("hashchange", navigate);
  }, []);

  useEffect(() => {
    let mounted = true;
    getVersion().then(
      (value) => { if (mounted) setVersion(`v${value}`); },
      () => { if (mounted) setVersion(""); },
    );
    invoke<Preferences>("preferences_read").then(
      (stored) => {
        if (mounted) setPreferences(stored);
        void invoke("backup_automatic").catch(() => { if (mounted) setLoadError(true); });
      },
      () => { if (mounted) setLoadError(true); },
    );
    return () => { mounted = false; };
  }, []);

  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);

  async function saveAppearance(appearance: Appearance) {
    const saved = await invoke<Appearance>("appearance_save", { appearance });
    setPreferences(current => current ? { ...current, appearance: saved } : current);
  }

  async function save(draft: Preferences) {
    const saved = await invoke<Preferences>("preferences_save", { preferences: draft });
    setPreferences(saved);
    setPreview(undefined);
  }

  function renderLink(destination: Route) {
    const Icon = icons[destination];
    return (
      <a key={destination} href={`#${destination}`} aria-current={route === destination ? "page" : undefined}>
        <Icon size={17} aria-hidden="true" />{destination === "espaces" ? <><span className="ctf-full">Capture the Flag</span><span className="ctf-short">CTF</span></> : labels.nav[destination]}
      </a>
    );
  }

  return (
    <div className="shell">
      <aside className="sidebar pane">
        <WindowControls labels={labels} />
        <a className="brand" href="#accueil" aria-label={labels.brand}>
          <img className="brand-mark" src="/cykit-mark.png" alt="" />
          Cykit
        </a>
        <PageSearch labels={labels} onNavigate={() => content.current?.focus()} />
        <nav className="navigation" aria-label={labels.navigation}>
          {(["accueil", "espaces", "outils", "environnements", "installations", "assistant"] as const).map(renderLink)}
          <div className="sidebar-footer">{(["reglages", "a-propos"] as const).map(renderLink)}</div>
        </nav>
      </aside>

      <main className="stage pane" ref={content} tabIndex={-1}>
        <div className="stage-drag" data-tauri-drag-region />
        <div className="page">
          {(loadError || windowError) && <p role="alert" className="inline-error">{windowError ? labels.windowError : labels.storageError}</p>}
          {backgroundNotices.length > 0 && <div role="status" className="about pane">{backgroundNotices.map((notice, index) => <p key={index}>{notice}</p>)}</div>}
          {route === "accueil" && <Dashboard labels={labels} weeklyGoal={preferences?.weeklyGoalMinutes} />}
          <div hidden={route !== "espaces"}><Sessions labels={labels} notifications={preferences?.notifications ?? true} /></div>
          <ToolkitHub page={route} labels={labels} />
          <div hidden={route !== "assistant"}><Assistant active={route === "assistant"} /></div>
          {route === "a-propos" && <About labels={labels} version={version} />}
          {route === "reglages" && (preferences
            ? <PreferencesPage initial={preferences} labels={labels} mode={mode} onPreview={setPreview} onAppearanceSave={saveAppearance} onSave={save} />
            : <p role="status">{loadError ? labels.storageError : labels.loading}</p>)}
          <Updates english={locale === "en"} expanded={route === "a-propos" || route === "reglages"} automatic={preferences?.checkUpdates} currentVersion={version} />
        </div>
      </main>
    </div>
  );
}

function normalized(text: string) {
  return text.toLowerCase().normalize("NFD").replace(/\p{Diacritic}/gu, "");
}

function PageSearch({ labels, onNavigate }: { labels: Copy; onNavigate: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState("");

  function open() {
    if (!dialog.current?.open) {
      dialog.current?.showModal();
      input.current?.focus();
    }
  }

  useEffect(() => {
    function keyboardShortcut(event: KeyboardEvent) {
      if (event.ctrlKey && event.key.toLowerCase() === "k") {
        event.preventDefault();
        open();
      }
    }
    window.addEventListener("keydown", keyboardShortcut);
    return () => window.removeEventListener("keydown", keyboardShortcut);
  }, []);

  const results = routes.filter((route) => normalized(`${labels.nav[route]} ${route === "espaces" ? "CTF" : route === "outils" ? "outils tools" : ""}`).includes(normalized(query.trim())));

  return (
    <>
      <Button className="search-trigger" type="button" aria-haspopup="dialog" aria-keyshortcuts="Control+K" onClick={open}>
        <Search size={15} aria-hidden="true" />
        <span>{labels.search}</span><kbd aria-hidden="true">Ctrl</kbd><kbd aria-hidden="true">K</kbd>
      </Button>
      <dialog ref={dialog} className="page-search pane" aria-label={labels.searchPage} onClose={() => setQuery("")}>
        <div className="search-input">
          <Search size={17} aria-hidden="true" />
          <Input ref={input} value={query} onChange={(event) => setQuery(event.target.value)} aria-label={labels.pageName} placeholder={labels.searchPage} />
          <Button type="button" onClick={() => dialog.current?.close()}>{labels.close}</Button>
        </div>
        <ul>
          {results.map((route) => {
            const Icon = icons[route];
            return (
              <li key={route}>
                <a href={`#${route}`} onClick={() => { dialog.current?.close(); onNavigate(); }}>
                  <Icon size={17} aria-hidden="true" />{labels.nav[route]}<ChevronRight size={15} aria-hidden="true" />
                </a>
              </li>
            );
          })}
        </ul>
        {results.length === 0 && <p role="status">{labels.noPages}</p>}
      </dialog>
    </>
  );
}

function About({ labels, version }: { labels: Copy; version?: string }) {
  const [openError, setOpenError] = useState(false);

  async function openGithub() {
    setOpenError(false);
    try {
      await invoke("open_platform", { platform: "github" });
    } catch {
      setOpenError(true);
    }
  }

  return (
    <>
      <header className="page-header"><h1>{labels.nav["a-propos"]}</h1></header>
      <section className="about pane" aria-labelledby="about-heading">
        <div className="about-heading">
          <div><h2 id="about-heading">Cykit</h2><p>{labels.about}</p></div>
          <Button type="button" className="secondary" onClick={() => void openGithub()}><ExternalLink size={16} aria-hidden="true" />GitHub</Button>
        </div>
        {openError && <p role="alert" className="inline-error">{labels.platformError}</p>}
        <dl><div><dt>{labels.version}</dt><dd>{version === "" ? labels.versionError : version ?? labels.loading}</dd></div><div><dt>{labels.license}</dt><dd>MIT</dd></div></dl>
      </section>
    </>
  );
}

createRoot(document.getElementById("root")!).render(<StrictMode><App /></StrictMode>);
