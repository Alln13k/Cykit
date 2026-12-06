import { Button, Input, Select } from "./ui.tsx";
import { invoke } from "@tauri-apps/api/core";
import { FitAddon } from "@xterm/addon-fit";
import { Terminal } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { useEffect, useRef, useState } from "react";
import type { Copy } from "./copy.ts";

type Layout = { kind: string; cwd?: string; x: number; y: number; width: number; height: number };
type WindowInfo = Layout & { id: number };
type Output = { data: number[]; truncated: boolean; exited: boolean };

export function TerminalPane({ item, onMove, onSize, onClose, labels }: {
  item: WindowInfo;
  onMove: (x: number, y: number) => void;
  onSize: (width: number, height: number) => void;
  onClose: () => void;
  labels: Copy;
}) {
  const host = useRef<HTMLDivElement>(null);
  const instance = useRef<Terminal>(null);
  const dragOffset = useRef({ x: 0, y: 0 });
  const [problem, setProblem] = useState(false);
  const labelsRef = useRef(labels);
  labelsRef.current = labels;

  useEffect(() => {
    if (!host.current) return;
    let active = true;
    let timer: number | undefined;
    let inputQueue = Promise.resolve();
    let queuedBytes = 0;
    const terminal = new Terminal({
      cursorBlink: false, scrollback: 3000, fontSize: 13,
      fontFamily: '"Cascadia Mono", Consolas, monospace',
      theme: { background: "#181c25", foreground: "#edf0f5" },
    });
    instance.current = terminal;
    const fit = new FitAddon();
    terminal.loadAddon(fit);
    terminal.open(host.current);

    const fitToView = () => {
      if (!active || !host.current?.clientWidth || !host.current?.clientHeight) return;
      try {
        const panel = host.current.parentElement;
        if (panel) onSize(panel.offsetWidth, panel.offsetHeight);
        fit.fit();
        void invoke("terminal_resize", { id: item.id, cols: terminal.cols, rows: terminal.rows }).catch(() => setProblem(true));
      } catch {
        setProblem(true);
      }
    };
    const observer = new ResizeObserver(fitToView);
    const applyTheme = () => {
      const style = getComputedStyle(document.documentElement);
      const color = (name: string) => style.getPropertyValue(name).trim();
      terminal.options.theme = { background: color("--glass-solid"), foreground: color("--ink"), cursor: color("--ember"), selectionBackground: color("--selected") };
      terminal.options.fontSize = Number.parseFloat(color("--fs-sm")) || 13;
      fitToView();
    };
    applyTheme();
    window.addEventListener("cykit-appearance-changed", applyTheme);
    observer.observe(host.current);
    const input = terminal.onData((data) => {
      if (data.length > 65536) { setProblem(true); return; }
      const bytes = Array.from(new TextEncoder().encode(data));
      if (queuedBytes + bytes.length > 65536) { setProblem(true); return; }
      queuedBytes += bytes.length;
      inputQueue = inputQueue.then(async () => {
        for (let offset = 0; offset < bytes.length; offset += 8192) {
          await invoke("terminal_write", { id: item.id, data: bytes.slice(offset, offset + 8192) });
        }
      }).catch(() => { if (active) setProblem(true); }).finally(() => { queuedBytes -= bytes.length; });
    });

    const poll = async () => {
      if (!active) return;
      try {
        const output = await invoke<Output>("terminal_read", { id: item.id });
        if (!active) return;
        if (output.truncated) terminal.writeln(`\r\n[${labelsRef.current.terminalTruncated}]\r\n`);
        if (output.data.length) {
          await new Promise<void>((resolve) => terminal.write(new Uint8Array(output.data), resolve));
        }
        if (output.exited && output.data.length === 0) {
          terminal.writeln(`\r\n[${labelsRef.current.terminalExited}]`);
          return;
        }
      } catch {
        if (active) setProblem(true);
        return;
      }
      if (active) timer = window.setTimeout(() => void poll(), 180);
    };
    fitToView();
    void poll();
    return () => {
      active = false;
      if (timer !== undefined) window.clearTimeout(timer);
      observer.disconnect();
      window.removeEventListener("cykit-appearance-changed", applyTheme);
      input.dispose();
      terminal.dispose();
      instance.current = null;
    };
  }, [item.id]);

  return (
    <div className="terminal-window pane" style={{ left: item.x, top: item.y, width: item.width, height: item.height }}>
      <div className="terminal-header" draggable onDragStart={(event) => {
        const bounds = event.currentTarget.parentElement?.getBoundingClientRect();
        if (bounds) dragOffset.current = { x: event.clientX - bounds.left, y: event.clientY - bounds.top };
      }} onDragEnd={(event) => {
        const canvas = event.currentTarget.parentElement?.parentElement;
        const bounds = canvas?.getBoundingClientRect();
        if (canvas && bounds && event.clientX && event.clientY) {
          onMove(
            Math.min(16000, Math.max(0, event.clientX - bounds.left + canvas.scrollLeft - dragOffset.current.x)),
            Math.min(16000, Math.max(0, event.clientY - bounds.top + canvas.scrollTop - dragOffset.current.y)),
          );
        }
      }}>
        <strong>{item.kind.startsWith("wsl:") ? item.kind.slice(4) : item.kind === "cmd" ? "CMD" : item.kind === "powershell" || navigator.userAgent.includes("Windows") ? "PowerShell" : "Shell"} · {item.id}</strong>
        <Button type="button" title="Copier la sélection" onClick={() => { const text = instance.current?.getSelection(); if (text) void navigator.clipboard.writeText(text).catch(() => setProblem(true)); }}>Copier</Button>
        <Button type="button" title="Coller dans le terminal" onClick={() => { void navigator.clipboard.readText().then(text => instance.current?.paste(text)).catch(() => setProblem(true)); }}>Coller</Button>
        <Button type="button" aria-label={labels.terminalClose} onClick={onClose}>×</Button>
      </div>
      {problem && <p role="alert">{labels.terminalError}</p>}
      <div className="terminal-host" ref={host} />
    </div>
  );
}

export function TerminalWorkspace({ sessionId, labels }: { sessionId: number; labels: Copy }) {
  const [windows, setWindows] = useState<Record<number, WindowInfo[]>>({});
  const [busy, setBusy] = useState(false);
  const [shell, setShell] = useState("system");
  const [distributions, setDistributions] = useState<{ id: string; name: string }[]>([]);
  const [cwd, setCwd] = useState("");
  useEffect(() => {
    void invoke<{ environments: { id: string; name: string }[] }>("environment_inventory").then(i => setDistributions(i.environments.filter(e => e.id.startsWith("wsl:")))).catch(() => {});
    void invoke<{ environment: string; terminal: string; cwd: string }>("environment_settings", { settings: null }).then(s => { setShell(s.environment === "local" ? s.terminal : s.environment); setCwd(s.cwd); }).catch(() => {});
  }, []);
  const windowsPlatform = navigator.userAgent.includes("Windows");
  const [error, setError] = useState(false);
  const [closing, setClosing] = useState<{ owner: number; id: number }>();
  const confirmDialog = useRef<HTMLDialogElement>(null);
  const items = windows[sessionId] ?? [];
  const loaded = useRef(new Set<number>());
  const alive = useRef(true);
  const saves = useRef<Promise<void>>(Promise.resolve());
  const [loadingSessions, setLoadingSessions] = useState<Set<number>>(() => new Set());
  const [retry, setRetry] = useState(0);

  useEffect(() => {
    alive.current = true;
    return () => { alive.current = false; };
  }, []);

  useEffect(() => {
    if (loaded.current.has(sessionId)) return;
    loaded.current.add(sessionId);
    setLoadingSessions((previous) => new Set(previous).add(sessionId));
    const restore = async () => {
      const created: number[] = [];
      try {
        const entries = await invoke<Layout[]>("terminal_layout_load", { sessionId });
        const restored: WindowInfo[] = [];
        for (const entry of entries) {
          const id = await invoke<number>("terminal_create", { sessionId, kind: entry.kind, cwd: entry.cwd ?? null });
          created.push(id);
          restored.push({ ...entry, id });
        }
        if (!alive.current) {
          await Promise.all(created.map((id) => invoke("terminal_close", { id })));
          return;
        }
        setWindows((previous) => ({ ...previous, [sessionId]: restored }));
      } catch {
        await Promise.allSettled(created.map((id) => invoke("terminal_close", { id })));
        loaded.current.delete(sessionId);
        if (alive.current) setError(true);
      } finally {
        if (alive.current) setLoadingSessions((previous) => {
          const next = new Set(previous);
          next.delete(sessionId);
          return next;
        });
      }
    };
    void restore();
  }, [sessionId, retry]);

  useEffect(() => {
    const timeout = window.setTimeout(() => {
      for (const [owner, panes] of Object.entries(windows)) {
        const entries = panes.map(({ kind, cwd, x, y, width, height }) => ({ kind, cwd: cwd ?? "", x, y, width, height }));
        saves.current = saves.current.then(() => invoke<void>("terminal_layout_save", { sessionId: Number(owner), entries }))
          .catch(() => { if (alive.current) setError(true); });
      }
    }, 250);
    return () => window.clearTimeout(timeout);
  }, [windows]);

  async function create() {
    setBusy(true);
    setError(false);
    try {
      const id = await invoke<number>("terminal_create", { sessionId, kind: shell, cwd });
      setWindows((previous) => {
        const current = previous[sessionId] ?? [];
        return { ...previous, [sessionId]: [...current, { id, kind: shell, cwd, x: (current.length % 2) * 360, y: Math.floor(current.length / 2) * 220, width: 350, height: 210 }] };
      });
    } catch {
      setError(true);
    } finally {
      setBusy(false);
    }
  }

  useEffect(() => {
    if (closing && !confirmDialog.current?.open) confirmDialog.current?.showModal();
  }, [closing]);

  async function close(owner: number, id: number) {
    setBusy(true);
    try {
      await invoke("terminal_close", { id });
      setWindows((previous) => ({ ...previous, [owner]: previous[owner].filter((item) => item.id !== id) }));
      confirmDialog.current?.close();
      setClosing(undefined);
    } catch {
      setError(true);
    } finally {
      setBusy(false);
    }
  }

  function arrange(overlap: boolean) {
    setWindows((previous) => ({
      ...previous,
      [sessionId]: items.map((item, index) => {
        if (overlap) return { ...item, x: index * 36, y: index * 36 };
        const row = Math.floor(index / 2);
        let y = 0;
        for (let previous = 0; previous < row; previous += 1) {
          y += Math.max(items[previous * 2].height, items[previous * 2 + 1]?.height ?? 0) + 10;
        }
        return { ...item, x: index % 2 ? items[index - 1].width + 10 : 0, y };
      }),
    }));
  }

  return (
    <section className="terminal-section">
      <div className="platforms">
        <h2>{labels.terminals}</h2>
        <label className="field terminal-shell">{labels.nav.accueil === "Home" ? "Shell" : "Interpréteur"}<Select value={shell} onChange={(event) => setShell(event.target.value)}>
          {windowsPlatform ? <><option value="system">PowerShell</option><option value="cmd">CMD</option></> : <option value="system">Shell</option>}
          {distributions.map(d => <option key={d.id} value={d.id}>{d.name} (WSL)</option>)}
        </Select></label>
        <label className="field">Dossier de travail<Input value={cwd} onChange={event => setCwd(event.target.value)} placeholder="Dossier absolu, vide = défaut du shell" /></label>
        <Button type="button" className="secondary" disabled={busy || loadingSessions.has(sessionId) || !Object.hasOwn(windows, sessionId)} onClick={() => void create()}>{labels.terminalNew}</Button>
        {items.length > 1 && <><Button type="button" className="secondary" onClick={() => arrange(false)}>{labels.terminalSide}</Button><Button type="button" className="secondary" onClick={() => arrange(true)}>{labels.terminalStack}</Button></>}
      </div>
      {error && <div role="alert"><p>{labels.terminalError}</p>{!Object.hasOwn(windows, sessionId) && <Button type="button" className="secondary" onClick={() => { setError(false); loaded.current.delete(sessionId); setRetry((value) => value + 1); }}>{labels.terminalRetry}</Button>}</div>}
      <dialog ref={confirmDialog} className="page-search pane" onClose={() => setClosing(undefined)}>
        <p>{labels.terminalConfirm}</p>
        <div className="platforms">
          <Button type="button" className="secondary" disabled={busy} onClick={() => confirmDialog.current?.close()}>{labels.terminalCancel}</Button>
          <Button type="button" className="primary" disabled={busy || !closing} onClick={() => { if (closing) void close(closing.owner, closing.id); }}>{labels.terminalConfirmClose}</Button>
        </div>
      </dialog>
      {Object.entries(windows).map(([owner, panes]) => (
        <div className="terminal-canvas" hidden={Number(owner) !== sessionId} key={owner}>
          {panes.map((item) => <TerminalPane key={item.id} item={item} labels={labels}
            onClose={() => setClosing({ owner: Number(owner), id: item.id })}
            onSize={(width, height) => setWindows((previous) => {
              const panes = previous[Number(owner)];
              const existing = panes?.find((pane) => pane.id === item.id);
              if (!existing || (existing.width === width && existing.height === height)) return previous;
              return { ...previous, [Number(owner)]: panes.map((pane) => pane.id === item.id ? { ...pane, width, height } : pane) };
            })}
            onMove={(x, y) => setWindows((previous) => ({ ...previous, [Number(owner)]: previous[Number(owner)].map((pane) => pane.id === item.id ? { ...pane, x, y } : pane) }))} />)}
        </div>
      ))}
    </section>
  );
}
