import { Button, Input, Textarea } from "./ui.tsx";
import { invoke } from "@tauri-apps/api/core";
import { lazy, Suspense, useEffect, useState } from "react";
import { Check, Clock3, FolderKanban, Pause, Play, Plus, Save } from "lucide-react";
import type { Copy } from "./copy.ts";
import { History, Notebook } from "./Notebook.tsx";
const TerminalWorkspace = lazy(() => import("./TerminalWorkspace.tsx").then((module) => ({ default: module.TerminalWorkspace })));

type Session = {
  id: number;
  title: string;
  target: string;
  objective: string;
  createdAt: number;
  elapsedSeconds: number;
  completedAt: number | null;
  durationSeconds: number;
  runningSince: number | null;
  alertMask: number;
};

export function Sessions({ labels, notifications }: { labels: Copy; notifications: boolean }) {
  const [sessions, setSessions] = useState<Session[]>([]);
  const [current, setCurrent] = useState<Session>();
  const [error, setError] = useState(false);
  const [busy, setBusy] = useState(false);
  const [running, setRunning] = useState(false);
  const [duration, setDuration] = useState(60);
  const [notices, setNotices] = useState<string[]>([]);
  type TimerState = { elapsedSeconds: number; durationSeconds: number; running: boolean; alerts: string[] };

  async function updateTimer(id: number, action: string, seconds?: number) {
    const state = await invoke<TimerState>("timer_checkpoint", { id, action, duration: seconds ?? null });
    setCurrent((session) => session?.id === id ? { ...session, elapsedSeconds: state.elapsedSeconds, durationSeconds: state.durationSeconds, runningSince: state.running ? Math.floor(Date.now() / 1000) : null } : session);
    setSessions((items) => items.map((session) => session.id === id ? { ...session, elapsedSeconds: state.elapsedSeconds, durationSeconds: state.durationSeconds, runningSince: state.running ? Math.floor(Date.now() / 1000) : null } : session));
    const messages: Record<string, string> = { half: labels.halfway, "15": labels.remaining15, "5": labels.remaining5, "30": labels.remaining30 };
    if (notifications) setNotices((items) => [...items, ...state.alerts.map((alert) => messages[alert]).filter(Boolean)]);
    return state;
  }

  useEffect(() => {
    if (!running || !current) return;
    let active = true;
    let pending = false;
    const id = current.id;
    const tick = async () => {
      if (pending) return;
      pending = true;
      try {
        await updateTimer(id, "tick");
      } catch {
        if (active) { setRunning(false); setError(true); }
      } finally {
        pending = false;
      }
    };
    void tick();
    const timer = window.setInterval(() => void tick(), 1000);
    return () => { active = false; window.clearInterval(timer); };
  }, [running, current?.id]);

  async function refresh() {
    try {
      setSessions(await invoke<Session[]>("session_list"));
      setError(false);
    } catch {
      setError(true);
    }
  }

  useEffect(() => { void refresh(); }, []);

  useEffect(() => {
    let active = true;
    const imported = (event: Event) => {
      const id: unknown = (event as CustomEvent).detail;
      if (typeof id !== "number" || !Number.isSafeInteger(id) || id < 1) return;
      void invoke<Session[]>("session_list").then((items) => {
        if (!active) return;
        setSessions(items);
        const session = items.find((item) => item.id === id);
        if (session) { setCurrent(session); setRunning(session.runningSince !== null); setDuration(session.durationSeconds / 60); setNotices([]); }
      }).catch(() => { if (active) setError(true); });
    };
    window.addEventListener("cykit-session-created", imported);
    return () => { active = false; window.removeEventListener("cykit-session-created", imported); };
  }, []);

  async function create() {
    setBusy(true);
    try {
      const session = await invoke<Session>("session_create");
      setRunning(false);
      setDuration(60);
      setCurrent(session);
      await refresh();
    } catch {
      setError(true);
    } finally {
      setBusy(false);
    }
  }

  async function finish() {
    if (!current) return;
    setBusy(true);
    try {
      const state = await updateTimer(current.id, "pause");
      const finished = { ...current, elapsedSeconds: state.elapsedSeconds, completedAt: Math.floor(Date.now() / 1000), runningSince: null };
      await invoke("session_save", { session: finished });
      setCurrent(finished);
      setRunning(false);
      await refresh();
    } catch {
      setError(true);
    } finally {
      setBusy(false);
    }
  }

  async function save() {
    if (!current) return;
    setBusy(true);
    try {
      await invoke("session_save", { session: current });
      await refresh();
    } catch {
      setError(true);
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      <header className="page-header session-page-head">
        <div>
          <h1><span className="ctf-full">Capture the Flag</span><span className="ctf-short">CTF</span></h1>
          <p>{labels.sessionSubtitle}</p>
        </div>
        <Button type="button" className="primary" disabled={busy} onClick={() => void create()}><Plus size={17} aria-hidden="true" />{labels.newSession}</Button>
      </header>
      <section className="session-list pane" aria-label={labels.nav.espaces}>
        {error && <p role="alert" className="inline-error">{labels.storageError}</p>}
        {sessions.length === 0 ? (
          <div className="session-list-empty"><FolderKanban size={18} aria-hidden="true" /><span>{labels.noSessions}</span></div>
        ) : (
          <div className="session-tabs">
            {sessions.map((session) => <Button type="button" className="session-tab" aria-pressed={current?.id === session.id} key={session.id} onClick={() => { setRunning(session.runningSince !== null); setDuration(session.durationSeconds / 60); setNotices([]); setCurrent(session); }}><FolderKanban size={16} aria-hidden="true" /><span>{session.title || `CTF #${session.id}`}</span>{session.runningSince !== null && <span className="session-live" aria-label={labels.sessionRunning} />}</Button>)}
          </div>
        )}
      </section>
      {current && <section className="session-details pane">
        <div className="session-details-head">
          <div><p className="session-kicker">{labels.sessionDetails}</p><h2>{current.title || `CTF #${current.id}`}</h2></div>
          <span className={`session-status ${running ? "is-running" : ""}`}>{current.completedAt ? labels.sessionFinished : running ? labels.sessionRunning : labels.sessionPaused}</span>
        </div>
        <div className="session-details-grid">
          <div className="session-fields">
            <label className="field">{labels.sessionTitle}<Input value={current.title} maxLength={200} onChange={(event) => setCurrent({ ...current, title: event.target.value })} /></label>
            <label className="field">{labels.sessionTarget}<Input value={current.target} maxLength={500} onChange={(event) => setCurrent({ ...current, target: event.target.value })} /></label>
            <label className="field">{labels.sessionObjective}<Textarea value={current.objective} maxLength={10000} onChange={(event) => setCurrent({ ...current, objective: event.target.value })} /></label>
          </div>
          <div className="session-timer">
            <div className="session-timer-label"><Clock3 size={16} aria-hidden="true" />{labels.elapsed}</div>
            <p className="session-time">{String(Math.floor(current.elapsedSeconds / 3600)).padStart(2, "0")}<span>:</span>{String(Math.floor((current.elapsedSeconds % 3600) / 60)).padStart(2, "0")}<span>:</span>{String(current.elapsedSeconds % 60).padStart(2, "0")}</p>
            <label className="field">{labels.duration}
              <Input type="number" min="1" max="10080" value={duration} disabled={running}
                onChange={(event) => setDuration(Math.max(1, Math.min(10080, Number(event.target.value) || 1)))}
                onBlur={() => void updateTimer(current.id, "duration", duration * 60).catch(() => setError(true))} />
            </label>
            <Button type="button" className="secondary session-timer-action" disabled={Boolean(current.completedAt)} onClick={() => void updateTimer(current.id, running ? "pause" : "start", duration * 60).then((state) => setRunning(state.running)).catch(() => setError(true))}>{running ? <Pause size={15} aria-hidden="true" /> : <Play size={15} aria-hidden="true" />}{running ? labels.pause : labels.start}</Button>
          </div>
        </div>
        <div role="status" className="session-notices">{notices.map((notice) => <p key={notice}>{notice}</p>)}</div>
        <div className="session-actions">
          <Button type="button" className="secondary" disabled={busy} onClick={() => void save()}><Save size={15} aria-hidden="true" />{labels.save}</Button>
          {!current.completedAt && <Button type="button" className="secondary" disabled={busy} onClick={() => void finish()}><Check size={15} aria-hidden="true" />{labels.finish}</Button>}
        </div>
      </section>}
      {current && <Notebook sessionId={current.id} english={labels.nav.accueil === "Home"} />}
      {current && <Suspense fallback={<p role="status">{labels.loading}</p>}><TerminalWorkspace sessionId={current.id} labels={labels} /></Suspense>}
      <History sessions={sessions} english={labels.nav.accueil === "Home"} onSelect={(id) => {
        const session = sessions.find((item) => item.id === id);
        if (session) { setCurrent(session); setRunning(session.runningSince !== null); setDuration(session.durationSeconds / 60); setNotices([]); }
      }} />
    </>
  );
}
