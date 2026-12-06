import { Button, Input, Textarea, Select } from "./ui.tsx";
import { useEffect, useRef, useState } from "react";
import { ArrowUp, ArrowUpRight } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";
import rehypeHighlight from "rehype-highlight";
import { toolLogos } from "./toolLogos.ts";
import "./assistant.css";
type Message = { role: string; content: string; tool_calls?: unknown[] };
type Action = {
  actionId: number;
  action: {
    kind: string;
    tool: string;
    environment: string;
    content: string;
    plan?: { program: string; args: string[] };
  };
  result?: string;
};
export function GroqSettings() {
  const [key, setKey] = useState("");
  const [show, setShow] = useState(false);
  const [present, setPresent] = useState(false);
  const [status, setStatus] = useState("");
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    void invoke<boolean>("assistant_key", { key: null, delete: false })
      .then(setPresent)
      .catch((e) => setStatus(String(e)));
  }, []);
  async function act(action: string) {
    setBusy(true);
    setStatus("");
    try {
      if (action === "test") setStatus(await invoke<string>("assistant_test"));
      else {
        setPresent(
          await invoke<boolean>("assistant_key", {
            key: action === "save" ? key : null,
            delete: action === "delete",
          }),
        );
        setKey("");
        setStatus(
          action === "delete"
            ? "Clé supprimée du coffre"
            : "Clé enregistrée dans le coffre système",
        );
      }
    } catch (e) {
      setStatus(String(e));
    } finally {
      setBusy(false);
    }
  }
  return (
    <section className="about pane assistant-settings">
      <h2>Assistant · Groq</h2>
      <p>Modèle : openai/gpt-oss-20b</p>
      <p>
        {present
          ? "Une clé est enregistrée dans le coffre système."
          : "Aucune clé enregistrée."}
      </p>
      <label className="field">
        Clé API personnelle
        <Input
          type={show ? "text" : "password"}
          value={key}
          onChange={(e) => setKey(e.target.value)}
          autoComplete="off"
          spellCheck={false}
        />
      </label>
      <div className="platforms">
        <Button
          type="button"
          className="secondary"
          onClick={() => setShow(!show)}
        >
          {show ? "Masquer" : "Afficher"}
        </Button>
        <Button
          type="button"
          disabled={busy || !key}
          onClick={() => void act("save")}
        >
          Enregistrer
        </Button>
        <Button
          type="button"
          disabled={busy || !present}
          onClick={() => void act("test")}
        >
          Tester la connexion
        </Button>
        <Button
          type="button"
          disabled={busy || !present}
          onClick={() => void act("delete")}
        >
          Supprimer la clé
        </Button>
      </div>
      <p role="status">{status}</p>
      <small>
        La conversation et le contexte choisi sont transmis à Groq lors de
        l’envoi. La clé n’est jamais renvoyée par le backend.
      </small>
    </section>
  );
}
function RichText({ text }: { text: string }) {
  return (
    <Markdown
      remarkPlugins={[remarkGfm]}
      rehypePlugins={[rehypeHighlight]}
      components={{
        pre: ({ children }) => (
          <div className="assistant-code">
            <Button
              type="button"
              className="secondary"
              onClick={(e) => {
                const text =
                  e.currentTarget.parentElement?.querySelector("pre")
                    ?.textContent ?? "";
                void navigator.clipboard.writeText(text);
              }}
            >
              Copier
            </Button>
            <pre>{children}</pre>
          </div>
        ),
        a: ({ children }) => <span>{children}</span>,
      }}
    >
      {text}
    </Markdown>
  );
}
export function Assistant({ active }: { active: boolean }) {
  const [threads, setThreads] = useState<{ id: number; title: string }[]>([]);
  const [id, setId] = useState<number>();
  const [messages, setMessages] = useState<Message[]>([]);
  const [text, setText] = useState("");
  const [draft, setDraft] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [actions, setActions] = useState<Action[]>([]);
  const [environment, setEnvironment] = useState("local");
  const [environments, setEnvironments] = useState<
    { id: string; name: string }[]
  >([]);
  const [sessions, setSessions] = useState<{ id: number; title: string }[]>([]);
  const [session, setSession] = useState("");
  const [cards, setCards] = useState<
    { id: string; name: string; description: string }[]
  >([]);
  const end = useRef<HTMLDivElement>(null);
  const composer = useRef<HTMLTextAreaElement>(null);
  const deleteDialog = useRef<HTMLDialogElement>(null);
  const [deleting, setDeleting] = useState<number>();
  useEffect(() => {
    const node = composer.current;
    if (node) { node.style.height = 'auto'; node.style.height = `${Math.min(220, Math.max(56, node.scrollHeight))}px`; }
  }, [text]);
  async function refresh() {
    setThreads(await invoke("assistant_history", { id: null, delete: false }));
  }
  useEffect(() => {
    if (!active) return;
    void refresh().catch((e) => setError(String(e)));
    void invoke<{ environments: { id: string; name: string }[] }>(
      "environment_inventory",
    )
      .then((v) => setEnvironments(v.environments))
      .catch((e) => setError(String(e)));
    void invoke<{ environment: string }>("environment_settings", {
      settings: null,
    })
      .then((s) => setEnvironment(s.environment))
      .catch((e) => setError(String(e)));
    void invoke<{ id: number; title: string }[]>("session_list").then(
      setSessions,
      (e) => setError(String(e)),
    );
  }, [active]);
  useEffect(() => {
    end.current?.scrollIntoView({ block: "nearest" });
  }, [draft, messages]);
  async function open(id?: number) {
    if (busy) return;
    setId(id);
    setActions([]);
    setCards([]);
    setDraft("");
    setMessages(
      id ? await invoke("assistant_history", { id, delete: false }) : [],
    );
  }
  async function send() {
    if (!text.trim() || busy) return;
    setBusy(true);
    setError("");
    setDraft("");
    setActions([]);
    setCards([]);
    const outgoing = text;
    setText("");
    setMessages((m) => [...m, { role: "user", content: outgoing }]);
    let delta: (() => void) | undefined;
    let tool: (() => void) | undefined;
    try {
      delta = await listen<string>("assistant-delta", (e) =>
        setDraft((d) => d + e.payload),
      );
      tool = await listen<unknown>("assistant-tool", (e) => {
        const v = e.payload as Action;
        if (v.actionId) setActions((a) => [...a, v]);
        const payload = e.payload;
        if (Array.isArray(payload))
          setCards((c) => [
            ...c,
            ...payload.filter(
              (t): t is { id: string; name: string; description: string } =>
                !!t?.id && !!t?.name,
            ),
          ]);
      });
      const next = await invoke<number>("assistant_send", {
        id: id ?? null,
        text: outgoing,
        environment,
        session: session ? Number(session) : null,
      });
      setId(next);
      setMessages(
        await invoke("assistant_history", { id: next, delete: false }),
      );
      setDraft("");
      await refresh();
    } catch (e) {
      setError(String(e));
      await refresh();
    } finally {
      delta?.();
      tool?.();
      setBusy(false);
    }
  }
  async function confirm(a: Action, confirmed: boolean) {
    setBusy(true);
    try {
      const result = await invoke<{
        job?: number;
        terminal?: number;
        saved?: boolean;
      }>("assistant_confirm", { actionId: a.actionId, confirmed });
      setActions((list) =>
        list.map((x) =>
          x.actionId === a.actionId
            ? {
                ...x,
                result: confirmed ? "Action confirmée et traitée" : "Annulée",
              }
            : x,
        ),
      );
      if (result.job) location.hash = "#installations";
      if (result.terminal) {
        window.dispatchEvent(
          new CustomEvent("cykit-assistant-terminal", {
            detail: { id: result.terminal, environment: a.action.environment },
          }),
        );
        location.hash = "#environnements";
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  return (
    <section className="assistant">
      <dialog ref={deleteDialog} className="page-search pane" aria-labelledby="delete-thread-title">
        <h2 id="delete-thread-title">Supprimer cette conversation ?</h2>
        <p>Cette conversation sera supprimée de l’historique local.</p>
        <div className="platforms"><Button type="button" onClick={() => deleteDialog.current?.close()}>Annuler</Button><Button type="button" className="primary" disabled={busy || deleting === undefined} onClick={() => {
          setBusy(true);
          void invoke('assistant_history', {id: deleting, delete: true}).then(async () => {
            if (id === deleting) { setId(undefined); setMessages([]); setActions([]); setCards([]); }
            await refresh(); deleteDialog.current?.close();
          }).catch(e => setError(String(e))).finally(() => setBusy(false));
        }}>Supprimer</Button></div>
      </dialog>
      <header className="page-header">
        <h1>Assistant</h1>
        <p>
          Ton contexte Cykit, les bons outils et des actions contrôlées · Groq /
          gpt-oss-20b
        </p>
      </header>
      <div className="assistant-layout">
        <aside className="about pane assistant-history">
          <Button disabled={busy} onClick={() => void open()}>
            Nouvelle conversation
          </Button>
          {threads.map((t) => (
            <div key={t.id} className="assistant-thread">
              <Button
                className="secondary"
                disabled={busy}
                aria-current={id === t.id ? "true" : undefined}
                onClick={() => void open(t.id)}
              >
                {t.title}
              </Button>
              <Button
                className="secondary"
                disabled={busy}
                aria-label={`Supprimer ${t.title}`}
                onClick={() => {
                  setDeleting(t.id);
                  deleteDialog.current?.showModal();
                }}
              >
                ×
              </Button>
            </div>
          ))}
        </aside>
        <div className="assistant-conversation about pane">
          <div className="assistant-context">
            <label className="field">
              Environnement
              <Select
                disabled={busy}
                value={environment}
                onChange={(e) => setEnvironment(e.target.value)}
              >
                {environments.map((e) => (
                  <option key={e.id} value={e.id}>
                    {e.name}
                  </option>
                ))}
              </Select>
            </label>
            <label className="field">
              Partager une session CTF
              <Select
                disabled={busy}
                value={session}
                onChange={(e) => setSession(e.target.value)}
              >
                <option value="">Aucune donnée CTF partagée</option>
                {sessions.map((s) => (
                  <option key={s.id} value={s.id}>
                    {s.title || `Session ${s.id}`}
                  </option>
                ))}
              </Select>
            </label>
          </div>
          <small>
            Les messages et les résultats des fonctions consultées sont envoyés
            à Groq. Les notes ne sont accessibles que pour la session choisie.
          </small>
          <div className="assistant-messages" aria-live="polite">
            {!messages.length && (
              <div className="assistant-suggestions">
                {[
                  "Analyser un scan réseau",
                  "Me conseiller des outils pour mon CTF",
                  "Comment utiliser Nmap ?",
                  "Quels outils sont installés dans Kali ?",
                  "M’aider à analyser une application web",
                  "Expliquer une vulnérabilité",
                ].map((s) => (
                  <Button
                    key={s}
                    className="secondary"
                    onClick={() => setText(s)}
                  >
                    <span>{s}</span><ArrowUpRight size={17} aria-hidden="true" />
                  </Button>
                ))}
              </div>
            )}
            {messages
              .filter(
                (m) =>
                  (m.role === "user" || m.role === "assistant") && m.content,
              )
              .map((m, i) => (
                <article key={i} className={`assistant-message is-${m.role}`}>
                  <small>{m.role === "user" ? "Toi" : "Cykit"}</small>
                  <RichText text={m.content} />
                </article>
              ))}
            {draft && (
              <article className="assistant-message">
                <RichText text={draft} />
              </article>
            )}
            {busy && (
              <p role="status">Génération ou consultation des outils…</p>
            )}
            <div ref={end} />
          </div>
          {cards.length > 0 && (
            <div className="assistant-toolcards">
              {[...new Map(cards.map((t) => [t.id, t])).values()].map((t) => (
                <div key={t.id}>
                  <img src={toolLogos[t.id]} alt="" width={32} height={32} />
                  <strong>{t.name}</strong>
                  <p>{t.description}</p>
                  <a href="#outils">Ouvrir la Toolbox</a>
                </div>
              ))}
            </div>
          )}
          {actions.map((a) => (
            <div className="assistant-action" key={a.actionId}>
              <strong>
                {{
                  request_tool_installation: "Installer un outil",
                  open_environment_terminal: "Ouvrir un terminal",
                  add_ctf_note: "Ajouter une note CTF",
                }[a.action.kind] ?? "Action proposée"}{" "}
                · {a.action.tool || a.action.environment}
              </strong>
              {a.action.plan?.program && (
                <pre>
                  {a.action.plan.program} {a.action.plan.args.join(" ")}
                </pre>
              )}
              {a.action.content && <p>{a.action.content}</p>}
              {a.result ? (
                <p>{a.result}</p>
              ) : (
                <div className="platforms">
                  <Button disabled={busy} onClick={() => void confirm(a, true)}>
                    Confirmer l’action
                  </Button>
                  <Button
                    disabled={busy}
                    className="secondary"
                    onClick={() => void confirm(a, false)}
                  >
                    Annuler
                  </Button>
                </div>
              )}
            </div>
          ))}
          {error && (
            <p className="inline-error" role="alert">
              {error}
            </p>
          )}
          <form
            className="assistant-compose"
            onSubmit={(e) => {
              e.preventDefault();
              void send();
            }}
          >
            <label className="visually-hidden" htmlFor="assistant-message">
              Message
            </label>
            <Textarea
              ref={composer}
              rows={1}
              id="assistant-message"
              maxLength={32000}
              value={text}
              onChange={(e) => setText(e.target.value)}
              placeholder="Décris ton besoin ou colle les résultats de ton scan…"
              disabled={busy}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && !e.shiftKey && !e.nativeEvent.isComposing) { e.preventDefault(); void send(); }
              }}
            />
            <div className="assistant-compose-footer"><span>{busy ? 'Génération en cours…' : 'Entrée pour envoyer · Maj + Entrée pour une nouvelle ligne'}</span><Button className="primary assistant-send" disabled={busy || !text.trim()} aria-label="Envoyer le message" title="Envoyer le message"><ArrowUp size={18} aria-hidden="true" /></Button></div>
          </form>
        </div>
      </div>
    </section>
  );
}
