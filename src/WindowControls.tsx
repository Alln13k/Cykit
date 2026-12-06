import { Button } from "./ui.tsx";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Maximize, Minimize, Minus, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import type { Copy } from "./copy.ts";

export function WindowControls({ labels }: { labels: Copy }) {
  const [fullscreen, setFullscreen] = useState(false);
  const [error, setError] = useState(false);
  const [confirmClose, setConfirmClose] = useState(false);
  const [closing, setClosing] = useState(false);
  const [installationActive, setInstallationActive] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    listen("installation-active", () => setInstallationActive(true)).then((off) => {
      if (disposed) off(); else unlisten = off;
    }).catch(() => setError(true));
    return () => { disposed = true; unlisten?.(); };
  }, []);

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    listen("terminal-close-requested", () => setConfirmClose(true)).then((off) => {
      if (disposed) off();
      else unlisten = off;
    }).catch(() => { if (!disposed) setError(true); });
    return () => { disposed = true; unlisten?.(); };
  }, []);

  useEffect(() => {
    if (confirmClose && !dialog.current?.open) dialog.current?.showModal();
  }, [confirmClose]);

  async function run(action: "close" | "minimize" | "fullscreen") {
    setError(false);
    try {
      const window = getCurrentWindow();
      if (action === "fullscreen") {
        await window.setFullscreen(!fullscreen);
        setFullscreen(!fullscreen);
      } else {
        await window[action]();
      }
    } catch {
      setError(true);
    }
  }

  async function closeTerminals() {
    setClosing(true);
    try {
      await invoke("terminal_close_all");
      await getCurrentWindow().close();
    } catch {
      setError(true);
      setClosing(false);
    }
  }

  return (
    <div className="titlebar" data-tauri-drag-region>
      <div className="traffic" role="group" aria-label={labels.window}>
        <Button type="button" className="traffic-close" aria-label={labels.closeWindow} onClick={() => void run("close")}><X aria-hidden="true" /></Button>
        <Button type="button" className="traffic-minimize" aria-label={labels.minimize} onClick={() => void run("minimize")}><Minus aria-hidden="true" /></Button>
        <Button type="button" className="traffic-fullscreen" aria-pressed={fullscreen} aria-label={labels.fullscreen} onClick={() => void run("fullscreen")}>
          {fullscreen ? <Minimize aria-hidden="true" /> : <Maximize aria-hidden="true" />}
        </Button>
      </div>
      {error && <span role="alert" className="window-error">{labels.windowError}</span>}
      {installationActive && <span role="status" className="window-error">{labels.nav.accueil === "Home" ? "Finish the tool installation before closing Cykit." : "Termine l’installation de l’outil avant de fermer Cykit."}</span>}
      <dialog ref={dialog} className="page-search pane" onClose={() => setConfirmClose(false)}>
        <p>{labels.terminalExit}</p>
        {error && <p role="alert" className="inline-error">{labels.windowError}</p>}
        <div className="platforms">
          <Button type="button" className="secondary" disabled={closing} onClick={() => dialog.current?.close()}>{labels.terminalCancel}</Button>
          <Button type="button" className="primary" disabled={closing} onClick={() => void closeTerminals()}>{labels.closeWindow}</Button>
        </div>
      </dialog>
    </div>
  );
}
