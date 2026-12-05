import { useEffect, useRef, useState } from "react";
import init, { Notebook as RustNotebook, History as RustHistory, Catalog as RustCatalog, RootMePanel as RustRootMePanel, Dashboard as RustDashboard } from "./rust-ui/cykit_ui.js";
import wasmUrl from "./rust-ui/cykit_ui_bg.wasm?url";

let ready: Promise<unknown> | undefined;
export function RustDashboardView({ english, weeklyGoal }: { english: boolean; weeklyGoal: number }) {
  const host = useRef<HTMLDivElement>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let active = true;
    let view: RustDashboard | undefined;
    ready ??= init({ module_or_path: wasmUrl });
    void ready.then(() => {
      if (active && host.current) view = new RustDashboard(host.current, english, weeklyGoal);
    }).catch(() => { if (active) setFailed(true); });
    return () => { active = false; view?.free(); };
  }, [english, weeklyGoal]);
  return <>{failed && <p role="alert">{english ? "Dashboard unavailable." : "Accueil indisponible."}</p>}<div ref={host} /></>;
}

export function RootMeSettings({ english }: { english: boolean }) {
  const host = useRef<HTMLDivElement>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let active = true;
    let view: RustRootMePanel | undefined;
    ready ??= init({ module_or_path: wasmUrl });
    void ready.then(() => {
      if (active && host.current) view = new RustRootMePanel(host.current, english, (id: number) => {
        window.dispatchEvent(new CustomEvent("cykit-session-created", { detail: id }));
        location.hash = "#espaces";
      });
    }).catch(() => { if (active) setFailed(true); });
    return () => { active = false; view?.free(); };
  }, [english]);
  return <>{failed && <p role="alert">Root-Me unavailable</p>}<div ref={host} /></>;
}
export function Catalog({ english }: { english: boolean }) {
  const host = useRef<HTMLDivElement>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let active = true;
    let view: RustCatalog | undefined;
    ready ??= init({ module_or_path: wasmUrl });
    void ready.then(() => {
      if (active && host.current) view = new RustCatalog(host.current, english);
    }).catch(() => { if (active) setFailed(true); });
    return () => { active = false; view?.free(); };
  }, [english]);
  return <>{failed && <p role="alert">{english ? "Catalog unavailable." : "Catalogue indisponible."}</p>}<div ref={host} /></>;
}
export function Notebook({ sessionId, english }: { sessionId: number; english: boolean }) {
  const host = useRef<HTMLDivElement>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let active = true;
    let view: RustNotebook | undefined;
    ready ??= init({ module_or_path: wasmUrl });
    void ready.then(() => {
      if (active && host.current) view = new RustNotebook(host.current, BigInt(sessionId), english);
    }).catch(() => { if (active) setFailed(true); });
    return () => { active = false; view?.free(); };
  }, [sessionId, english]);
  return <>{failed && <p role="alert">{english ? "Notebook unavailable." : "Carnet indisponible."}</p>}<div ref={host} /></>;
}

export function History({ sessions, onSelect, english }: { sessions: unknown[]; onSelect: (id: number) => void; english: boolean }) {
  const host = useRef<HTMLDivElement>(null);
  const callback = useRef(onSelect);
  callback.current = onSelect;
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let active = true;
    let view: RustHistory | undefined;
    ready ??= init({ module_or_path: wasmUrl });
    void ready.then(() => {
      if (active && host.current) view = new RustHistory(host.current, sessions, (id: number) => callback.current(id), english);
    }).catch(() => { if (active) setFailed(true); });
    return () => { active = false; view?.free(); };
  }, [sessions, english]);
  return <>{failed && <p role="alert">{english ? "History unavailable." : "Historique indisponible."}</p>}<div ref={host} /></>;
}
