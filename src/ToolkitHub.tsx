import { Button, Input, Textarea, Select } from "./ui.tsx";
import { lazy, Suspense, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
const TerminalPane = lazy(() =>
  import("./TerminalWorkspace.tsx").then((m) => ({ default: m.TerminalPane })),
);
import {
  Star,
  Search,
  ExternalLink,
  TerminalSquare,
  Download,
  RefreshCw,
} from "lucide-react";
import type { Copy } from "./copy.ts";
import { toolLogos } from "./toolLogos.ts";

type Tool = {
  id: string;
  name: string;
  category: string;
  binary: string;
  apt: string;
  winget: string;
  url: string;
  documentation: string;
  description: string;
  example: string;
  gui: boolean;
  systems: string[];
  requirements: string[];
  methods: string[];
};
type Detection = {
  id: string;
  installed: boolean | null;
  path: string | null;
  version: string | null;
  error: string | null;
};
type Environment = {
  id: string;
  name: string;
  os: string;
  version: number | null;
  running: boolean;
  default: boolean;
};
type Inventory = {
  environments: Environment[];
  wslAvailable: boolean;
  status: string;
  prerequisites: string;
};
type Plan = {
  tool: string;
  environment: string;
  action: string;
  manager: string;
  program: string;
  args: string[];
  privileged: boolean;
  dependencies: string[];
  explanation: string;
};
type Job = {
  id: number;
  tool: string;
  environment: string;
  action: string;
  status: string;
  stage: string;
  log: string;
  createdAt: number;
  exitCode: number | null;
  verified: boolean;
  finishedAt: number | null;
};
type Settings = {
  environment: string;
  terminal: string;
  cwd: string;
  manager: string;
  density: string;
  variables: Record<string, string>;
};
const categories: Record<string, string> = {
  network: "Réseau et analyse",
  web: "Sécurité web",
  osint: "Recon et OSINT",
  password: "Mots de passe et hash",
  forensics: "Forensics et stéganographie",
  reverse: "Reverse Engineering",
  ctf: "CTF et développement",
  system: "Système et administration",
};
const clean = (s: string) => s.replace(/\x1b\[[0-?]*[ -/]*[@-~]/g, "");

export function ToolkitHub({ page, labels }: { page: string; labels: Copy }) {
  const [tools, setTools] = useState<Tool[]>([]);
  const [inventory, setInventory] = useState<Inventory>();
  const [settings, setSettings] = useState<Settings>({
    environment: "local",
    terminal: "system",
    cwd: "",
    manager: "auto",
    density: "normal",
    variables: {},
  });
  const [environment, setEnvironment] = useState("local");
  const [detections, setDetections] = useState<Detection[]>([]);
  const [favorites, setFavorites] = useState<string[]>([]);
  const [jobs, setJobs] = useState<Job[]>([]);
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState("");
  const [os, setOs] = useState("");
  const [installed, setInstalled] = useState(false);
  const [onlyFavorites, setOnlyFavorites] = useState(false);
  const [sort, setSort] = useState("name");
  const [detail, setDetail] = useState<Tool>();
  const [pending, setPending] = useState<Plan>();
  const [wslRequest, setWslRequest] = useState<{
    action: string;
    environment: string;
  }>();
  const [typedName, setTypedName] = useState("");
  const [message, setMessage] = useState("");
  const [info, setInfo] = useState("");
  const [busy, setBusy] = useState(false);
  const [scanBusy, setScanBusy] = useState(false);
  const [terminalIds, setTerminalIds] = useState<number[]>([]);
  const [activeTerminal, setActiveTerminal] = useState<number>();
  const [terminalKinds, setTerminalKinds] = useState<Record<number, string>>(
    {},
  );
  const [variables, setVariables] = useState("");
  const [input, setInput] = useState("");
  const [inputJob, setInputJob] = useState<number>();
  const confirm = useRef<HTMLDialogElement>(null);
  const detailDialog = useRef<HTMLDialogElement>(null);
  const request = useRef(0);
  const selectedEnvironment = useRef(environment);
  selectedEnvironment.current = environment;
  const alive = useRef(true);
  useEffect(() => {
    const accept = (event: Event) => {
      const { id, environment } = (event as CustomEvent<{id:number;environment:string}>).detail;
      setTerminalIds(ids => [...ids, id]); setActiveTerminal(id);
      setTerminalKinds(k => ({...k,[id]:environment}));
    };
    window.addEventListener("cykit-assistant-terminal", accept);
    return () => window.removeEventListener("cykit-assistant-terminal", accept);
  }, []);
  const visible = ["outils", "environnements", "installations"].includes(page);
  const current = inventory?.environments.find((e) => e.id === environment);
  const status = (id: string) => detections.find((d) => d.id === id);
  const error = (e: unknown) => setMessage(String(e));
  async function refreshJobs() {
    setJobs(await invoke<Job[]>("installation_list"));
  }
  async function refreshInventory() {
    setInventory(await invoke<Inventory>("environment_inventory"));
  }

  useEffect(() => {
    alive.current = true;
    void Promise.all([
      invoke<Tool[]>("toolbox_catalog"),
      invoke<Inventory>("environment_inventory"),
      invoke<string[]>("toolbox_favorites"),
      invoke<Settings>("environment_settings", { settings: null }),
    ])
      .then(([t, i, f, s]) => {
        if (!alive.current) return;
        setTools(t);
        setInventory(i);
        setFavorites(f);
        setSettings(s);
        setVariables(
          Object.entries(s.variables)
            .map(([k, v]) => `${k}=${v}`)
            .join("\n"),
        );
        if (i.environments.some((e) => e.id === s.environment))
          setEnvironment(s.environment);
      })
      .catch(error);
    return () => {
      alive.current = false;
    };
  }, []);
  useEffect(() => {
    let active = true;
    const poll = async () => {
      try {
        const list = await invoke<Job[]>("installation_list");
        if (active) setJobs(list);
      } catch {
        /* An explicit refresh reports errors. */
      }
    };
    void poll();
    const timer = window.setInterval(() => void poll(), 1500);
    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, []);
  async function scan() {
    const token = ++request.current;
    setScanBusy(true);
    setDetections([]);
    try {
      const result = await invoke<Detection[]>("toolbox_detect", {
        environment,
        id: null,
      });
      if (request.current === token) setDetections(result);
    } catch (e) {
      error(e);
    } finally {
      if (request.current === token) setScanBusy(false);
    }
  }
  useEffect(() => {
    if (visible && page === "outils") void scan();
  }, [environment, page]);
  const completed = jobs
    .filter((j) => j.status !== "running")
    .map((j) => j.id)
    .join(",");
  const previous = useRef(completed);
  useEffect(() => {
    if (previous.current !== completed) {
      previous.current = completed;
      if (page === "outils") void scan();
      void refreshInventory().catch(error);
    }
  }, [completed]);
  useEffect(() => {
    if (pending) confirm.current?.showModal();
  }, [pending]);
  useEffect(() => {
    if (detail) detailDialog.current?.showModal();
  }, [detail]);

  async function plan(tool: Tool, action: string, target = environment) {
    setBusy(true);
    setMessage("");
    setWslRequest(undefined);
    try {
      setPending(
        await invoke<Plan>("toolbox_plan", {
          id: tool.id,
          environment: target,
          action,
          manager: settings.manager,
        }),
      );
    } catch (e) {
      error(e);
    } finally {
      setBusy(false);
    }
  }
  async function wsl(action: string) {
    setBusy(true);
    setMessage("");
    setTypedName("");
    try {
      setPending(await invoke<Plan>("wsl_plan", { action, environment }));
      setWslRequest({ action, environment });
    } catch (e) {
      error(e);
    } finally {
      setBusy(false);
    }
  }
  async function execute() {
    if (!pending) return;
    setBusy(true);
    setMessage("");
    try {
      const id = wslRequest
        ? await invoke<number>("wsl_execute", {
            ...wslRequest,
            confirmed: true,
            typedName,
          })
        : await invoke<number>("installation_start", {
            id: pending.tool,
            environment: pending.environment,
            action: pending.action,
            manager: pending.manager,
            confirmed: true,
          });
      confirm.current?.close();
      detailDialog.current?.close();
      setPending(undefined);
      setInputJob(id);
      await refreshJobs();
      location.hash = "#installations";
    } catch (e) {
      error(e);
    } finally {
      setBusy(false);
    }
  }
  async function openTerminal(tool?: Tool) {
    setBusy(true);
    setMessage("");
    try {
      const id = await invoke<number>("execution_terminal", {
        environment,
        cwd: settings.cwd,
        tool: tool?.id ?? null,
        terminal: settings.terminal,
      });
      setTerminalKinds((k) => ({
        ...k,
        [id]: environment === "local" ? settings.terminal : environment,
      }));
      setTerminalIds((ids) => [...ids, id]);
      setActiveTerminal(id);
      detailDialog.current?.close();
    } catch (e) {
      error(e);
    } finally {
      setBusy(false);
    }
  }
  async function showDetail(tool: Tool) {
    setDetail(tool);
    const target = environment;
    try {
      const [d] = await invoke<Detection[]>("toolbox_detect", {
        environment,
        id: tool.id,
      });
      if (selectedEnvironment.current === target)
        setDetections((list) => [...list.filter((t) => t.id !== tool.id), d]);
    } catch (e) {
      error(e);
    }
  }
  async function favorite(tool: Tool) {
    try {
      await invoke("tool_favorite", {
        id: tool.id,
        favorite: !favorites.includes(tool.id),
      });
      setFavorites(await invoke<string[]>("toolbox_favorites"));
    } catch (e) {
      error(e);
    }
  }
  async function saveSettings() {
    try {
      setSettings(
        await invoke<Settings>("environment_settings", {
          settings: {
            ...settings,
            environment,
            variables: Object.fromEntries(
              variables
                .split(/\r?\n/)
                .filter(Boolean)
                .map((line) => {
                  const i = line.indexOf("=");
                  if (i < 1) throw new Error("Variable attendue : NOM=valeur");
                  return [line.slice(0, i), line.slice(i + 1)];
                }),
            ),
          },
        }),
      );
      setMessage("Préférences d’exécution enregistrées.");
    } catch (e) {
      error(e);
    }
  }
  const filtered = tools
    .filter(
      (tool) =>
        (!category || category === tool.category) &&
        (!query ||
          `${tool.name} ${tool.description} ${tool.binary}`
            .toLocaleLowerCase()
            .includes(query.toLocaleLowerCase())) &&
        (!onlyFavorites || favorites.includes(tool.id)) &&
        (!installed || status(tool.id)?.installed === true) &&
        (!os || tool.systems.includes(os)),
    )
    .sort((a, b) =>
      sort === "installed"
        ? Number(status(b.id)?.installed === true) -
            Number(status(a.id)?.installed === true) ||
          a.name.localeCompare(b.name)
        : a.name.localeCompare(b.name),
    );
  return (
    <div hidden={!visible} className="toolkit">
      <header className="page-header">
        <h1>
          {page === "outils"
            ? "Toolbox"
            : page === "installations"
              ? "Installations"
              : "Environnements Linux"}
        </h1>
        <p>
          {page === "outils"
            ? "Outils pour les CTF, laboratoires et environnements autorisés."
            : "Exécution native, état réel et historique local."}
        </p>
      </header>
      {message && (
        <p role="status" className="about pane">
          {message}
        </p>
      )}
      <div className="toolkit-toolbar about pane">
        <label className="field">
          Environnement cible
          <Select
            value={environment}
            onChange={(e) => setEnvironment(e.target.value)}
          >
            {(inventory?.environments ?? [{ id: "local", name: "Local" }]).map(
              (e) => (
                <option key={e.id} value={e.id}>
                  {e.name}
                </option>
              ),
            )}
          </Select>
        </label>
        <Button
          className="secondary"
          disabled={busy}
          onClick={() => void openTerminal()}
        >
          <TerminalSquare size={16} />
          Terminal
        </Button>
        <Button
          className="secondary"
          disabled={busy || scanBusy}
          onClick={() =>
            void (page === "outils" ? scan() : refreshInventory()).catch(error)
          }
        >
          <RefreshCw size={16} />
          Actualiser
        </Button>
      </div>
      {page === "outils" && (
        <>
          <div className="toolkit-toolbar">
            <label className="field">
              <span>
                <Search size={14} /> Rechercher
              </span>
              <Input
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Nom, description, commande…"
              />
            </label>
            <label className="field">
              Catégorie
              <Select
                value={category}
                onChange={(e) => setCategory(e.target.value)}
              >
                <option value="">Toutes</option>
                {Object.entries(categories).map(([id, name]) => (
                  <option key={id} value={id}>
                    {name}
                  </option>
                ))}
              </Select>
            </label>
            <label className="field">
              Système
              <Select value={os} onChange={(e) => setOs(e.target.value)}>
                <option value="">Tous</option>
                <option value="windows">Windows</option>
                <option value="linux">Linux / WSL / Kali</option>
              </Select>
            </label>
            <label className="field">
              Tri
              <Select value={sort} onChange={(e) => setSort(e.target.value)}>
                <option value="name">Alphabétique</option>
                <option value="installed">Installés en premier</option>
              </Select>
            </label>
            <label className="check">
              <Input
                type="checkbox"
                checked={installed}
                onChange={(e) => setInstalled(e.target.checked)}
              />
              Installés uniquement
            </label>
            <label className="check">
              <Input
                type="checkbox"
                checked={onlyFavorites}
                onChange={(e) => setOnlyFavorites(e.target.checked)}
              />
              Favoris
            </label>
          </div>
          <p role="status">
            {scanBusy
              ? "Détection dans l’environnement sélectionné…"
              : `${filtered.length} outils — une absence de détection ne prouve pas une absence du disque.`}
          </p>
          <div
            className={`toolkit-grid ${settings.density === "compact" ? "is-compact" : ""}`}
          >
            {filtered.map((tool) => (
              <article key={tool.id} className="tool-card about pane">
                <div className="tool-heading">
                  <img
                    className="tool-logo"
                    src={toolLogos[tool.id] ?? "/cykit-mark.png"}
                    alt=""
                    width={40}
                    height={40}
                    loading="lazy"
                    decoding="async"
                  />
                  <h2>{tool.name}</h2>
                  <Button
                    className="tool-favorite secondary"
                    aria-label={`Favori ${tool.name}`}
                    aria-pressed={favorites.includes(tool.id)}
                    onClick={() => void favorite(tool)}
                  >
                    <Star size={16} />
                  </Button>
                </div>
                <p>{tool.description}</p>
                <small>
                  {categories[tool.category]} ·{" "}
                  {tool.systems
                    .map((s) =>
                      s === "linux"
                        ? "Linux / WSL / Kali"
                        : s === "windows"
                          ? "Windows"
                          : "Web",
                    )
                    .join(" · ")}
                </small>
                <p>
                  {status(tool.id)?.installed === true
                    ? "Détecté"
                    : status(tool.id)?.installed === false
                      ? "Non détecté"
                      : "Non vérifié"}
                </p>
                <div className="platforms">
                  <Button
                    className="secondary"
                    onClick={() => void showDetail(tool)}
                  >
                    Voir la fiche
                  </Button>
                  {status(tool.id)?.installed && (
                    <Button
                      className="secondary"
                      disabled={busy}
                      onClick={() => void openTerminal(tool)}
                    >
                      Lancer
                    </Button>
                  )}
                </div>
              </article>
            ))}
          </div>
        </>
      )}
      {page === "environnements" && (
        <>
          {!inventory && (
            <p role="status">Détection de WSL et des prérequis Windows…</p>
          )}
          <section className="about pane">
            <h2>WSL2 et Kali Linux</h2>
            <p>
              WSL nécessite Windows, la virtualisation et les fonctionnalités
              système adaptées. L’installation peut demander une autorisation
              administrateur et un redémarrage.
            </p>
            <div className="platforms">
              <Button
                className="secondary"
                disabled={busy}
                onClick={() => void wsl("wsl-install")}
              >
                Configurer WSL2
              </Button>
              <Button
                className="secondary"
                disabled={busy || !inventory?.wslAvailable}
                onClick={() => void wsl("wsl-update")}
              >
                Mettre à jour WSL
              </Button>
              <Button
                className="secondary"
                disabled={busy || !inventory?.wslAvailable}
                onClick={() => void wsl("wsl-default2")}
              >
                WSL2 pour les nouvelles distributions
              </Button>
              <Button
                className="primary"
                disabled={
                  busy ||
                  !inventory?.wslAvailable ||
                  inventory.environments.some(
                    (e) => e.name.toLowerCase() === "kali-linux",
                  )
                }
                onClick={() => void wsl("kali-install")}
              >
                Installer Kali Linux
              </Button>
            </div>
            <p>
              WSL :{" "}
              {inventory?.wslAvailable
                ? "disponible"
                : "non disponible ou non confirmé"}{" "}
              · Kali :{" "}
              {inventory?.environments.some((e) =>
                e.name.toLowerCase().includes("kali"),
              )
                ? "enregistré — vérifier son fonctionnement"
                : "non enregistré"}
              . Le statut ci-dessous fournit les versions détectées; seule la
              commande de mise à jour vérifie leur actualité.
            </p>
            <pre className="tool-output">{inventory?.status}</pre>
            <details>
              <summary>
                Prérequis, virtualisation et fonctionnalités Windows
              </summary>
              <pre className="tool-output">{inventory?.prerequisites}</pre>
            </details>
          </section>
          <section className="about pane">
            <h2>Distribution sélectionnée : {current?.name ?? environment}</h2>
            <p>
              {current?.id !== "local" &&
                `WSL ${current?.version ?? "?"} · ${current?.running ? "en cours" : "arrêté"} · ${current?.default ? "distribution par défaut" : "secondaire"}`}
            </p>
            <p>
              Premier démarrage de Kali : choisis le nom et le mot de passe du
              premier utilisateur directement dans le terminal. Cykit ne les
              enregistre pas. L’enregistrement de la distribution ne signifie
              pas que cette initialisation est terminée.
            </p>
            <div className="platforms">
              <Button
                className="secondary"
                disabled={busy}
                onClick={() => void openTerminal()}
              >
                Initialiser / Ouvrir un terminal
              </Button>
              {current?.id.startsWith("wsl:") && (
                <>
                  <Button
                    className="secondary"
                    disabled={busy}
                    onClick={() => void wsl("distro-start")}
                  >
                    Démarrer
                  </Button>
                  <Button
                    className="secondary"
                    disabled={busy}
                    onClick={() => void wsl("distro-stop")}
                  >
                    Arrêter
                  </Button>
                  <Button
                    className="secondary"
                    disabled={busy}
                    onClick={() => void wsl("distro-restart")}
                  >
                    Redémarrer
                  </Button>
                  {current?.version === 1 && (
                    <Button
                      className="secondary"
                      disabled={busy}
                      onClick={() => void wsl("distro-version2")}
                    >
                      Convertir vers WSL2…
                    </Button>
                  )}
                  <Button
                    className="secondary"
                    disabled={busy}
                    onClick={() => void wsl("distro-default")}
                  >
                    Définir par défaut
                  </Button>
                  <Button
                    className="secondary"
                    onClick={() =>
                      void invoke("environment_files", {
                        id: environment,
                      }).catch(error)
                    }
                  >
                    Fichiers Linux
                  </Button>
                  <Button
                    className="secondary"
                    disabled={busy}
                    onClick={() => void wsl("distro-delete")}
                  >
                    Supprimer la distribution…
                  </Button>
                </>
              )}
              <Button
                className="secondary"
                onClick={() =>
                  void invoke<string>("environment_info", { id: environment })
                    .then(setInfo)
                    .catch(error)
                }
              >
                Vérifier le fonctionnement et les ressources
              </Button>
            </div>
            {current?.os === "linux" && (
              <div className="platforms">
                <Button
                  className="secondary"
                  disabled={busy}
                  onClick={() => void wsl("linux-update")}
                >
                  Actualiser les index APT
                </Button>
                <Button
                  className="secondary"
                  disabled={busy}
                  onClick={() => void wsl("linux-upgrade")}
                >
                  Mettre à niveau les paquets…
                </Button>
              </div>
            )}
            <pre className="tool-output">{info}</pre>
          </section>
          <section className="about pane">
            <h2>Préférences d’exécution</h2>
            <label className="field">
              Dossier de travail
              <Input
                value={settings.cwd}
                onChange={(e) =>
                  setSettings((s) => ({ ...s, cwd: e.target.value }))
                }
                placeholder="Chemin absolu Windows ou Linux"
              />
            </label>
            <Button
              className="secondary"
              onClick={() =>
                void invoke<string>("environment_path", {
                  id: environment,
                  path: settings.cwd,
                })
                  .then((cwd) => setSettings((s) => ({ ...s, cwd })))
                  .catch(error)
              }
            >
              Convertir en chemin Linux
            </Button>
            <label className="field">
              Terminal Windows préféré
              <Select
                value={settings.terminal}
                onChange={(e) =>
                  setSettings((s) => ({ ...s, terminal: e.target.value }))
                }
              >
                {["system", "powershell", "cmd"].map((v) => (
                  <option key={v}>{v}</option>
                ))}
              </Select>
            </label>
            <label className="field">
              Gestionnaire préféré
              <Select
                value={settings.manager}
                onChange={(e) =>
                  setSettings((s) => ({ ...s, manager: e.target.value }))
                }
              >
                {[
                  "auto",
                  "winget",
                  "apt",
                  "pipx",
                  "cargo",
                  "git",
                  "choco",
                  "scoop",
                ].map((v) => (
                  <option key={v}>{v}</option>
                ))}
              </Select>
            </label>
            <label className="field">
              Densité des cartes
              <Select
                value={settings.density}
                onChange={(e) =>
                  setSettings((s) => ({ ...s, density: e.target.value }))
                }
              >
                <option value="normal">Normale</option>
                <option value="compact">Compacte</option>
              </Select>
            </label>
            <label className="field">
              Variables des terminaux (NOM=valeur, une par ligne)
              <Textarea
                value={variables}
                onChange={(e) => setVariables(e.target.value)}
                placeholder="CTF_WORKSPACE=/home/user/ctf"
              />
            </label>
            <small>
              Valeurs enregistrées dans SQLite et ses sauvegardes : utiliser des
              variables non secrètes. Elles ne sont pas ajoutées aux commandes
              d’installation.
            </small>
            <Button className="primary" onClick={() => void saveSettings()}>
              Enregistrer avec cet environnement par défaut
            </Button>
          </section>
        </>
      )}
      {page === "installations" && (
        <>
          <p>
            Une installation à la fois pour éviter les conflits des
            gestionnaires. La progression suit les étapes et la sortie réelle;
            aucun pourcentage n’est inventé. L’interruption pendant la
            configuration des paquets n’est pas proposée.
          </p>
          {jobs.length === 0 && <p>Aucune installation enregistrée.</p>}
          {jobs.map((job) => (
            <section key={job.id} className="about pane">
              <h2>
                {tools.find((t) => t.id === job.tool)?.name ?? job.tool} ·{" "}
                {job.action}
              </h2>
              <p>
                {job.environment} — {job.status} — {job.stage}
              </p>
              <p>
                {Math.max(
                  0,
                  Math.floor(
                    (job.finishedAt ?? Date.now() / 1000) - job.createdAt,
                  ),
                )}{" "}
                s écoulées · Code : {job.exitCode ?? "en cours"} · Vérification
                : {job.verified ? "confirmée" : "non confirmée"}
              </p>
              {job.status === "running" && (
                <progress aria-label="Gestionnaire actif" />
              )}
              <details
                open={job.status === "running" || job.status === "failed"}
              >
                <summary>Sortie et erreurs</summary>
                <pre className="tool-output">{clean(job.log)}</pre>
              </details>
              {job.status === "running" && (
                <form
                  className="platforms"
                  onSubmit={(event) => {
                    event.preventDefault();
                    void invoke("installation_input", {
                      id: job.id,
                      data: input + "\r",
                    })
                      .then(() => setInput(""))
                      .catch(error);
                  }}
                >
                  <label className="field">
                    Réponse au gestionnaire (mot de passe sudo ou confirmation)
                    <Input
                      type="password"
                      autoComplete="off"
                      value={inputJob === job.id ? input : ""}
                      onChange={(e) => {
                        setInputJob(job.id);
                        setInput(e.target.value);
                      }}
                    />
                  </label>
                  <Button className="secondary">Envoyer</Button>
                </form>
              )}
              {job.status !== "running" &&
                tools.some((t) => t.id === job.tool) &&
                ["install", "uninstall"].includes(job.action) && (
                  <Button
                    className="secondary"
                    onClick={() => {
                      setEnvironment(job.environment);
                      void plan(
                        tools.find((t) => t.id === job.tool)!,
                        job.action,
                        job.environment,
                      );
                    }}
                  >
                    Préparer une nouvelle tentative
                  </Button>
                )}
            </section>
          ))}
        </>
      )}
      {terminalIds.length > 0 && (
        <section className="about pane">
          <h2>Terminaux</h2>
          <div className="platforms">
            {terminalIds.map((id) => (
              <Button
                className="secondary"
                key={id}
                onClick={() => setActiveTerminal(id)}
              >
                Terminal {id}
              </Button>
            ))}
          </div>
          {terminalIds.map((id) => (
            <div
              key={id}
              hidden={id !== activeTerminal}
              className="terminal-canvas toolkit-console"
            >
              <Suspense fallback={<p>Ouverture du terminal…</p>}>
                <TerminalPane
                  item={{
                    id,
                    kind: terminalKinds[id] ?? "system",
                    x: 0,
                    y: 0,
                    width: 700,
                    height: 440,
                  }}
                  labels={labels}
                  onMove={() => {}}
                  onSize={() => {}}
                  onClose={() => {
                    void invoke("terminal_close", { id })
                      .then(() => {
                        setTerminalIds((ids) => ids.filter((i) => i !== id));
                        setActiveTerminal(terminalIds.find((i) => i !== id));
                      })
                      .catch(error);
                  }}
                />
              </Suspense>
            </div>
          ))}
        </section>
      )}
      <dialog
        ref={detailDialog}
        className="page-search pane toolkit-dialog"
        onClose={() => setDetail(undefined)}
      >
        {detail && (
          <>
            <h2>{detail.name}</h2>
            <p>{detail.description}</p>
            <p>
              {categories[detail.category]} · {environment}
            </p>
            <p>
              Présence :{" "}
              {status(detail.id)?.installed === true
                ? "détectée"
                : status(detail.id)?.installed === false
                  ? "non détectée"
                  : "inconnue"}{" "}
              · Version : {status(detail.id)?.version ?? "non déterminée"}
            </p>
            <p>{status(detail.id)?.path ?? status(detail.id)?.error}</p>
            <p>
              Compatibilité : {detail.systems.join(" / ")}. Méthodes :{" "}
              {detail.methods.join(", ") ||
                "configuration système / source officielle"}
              . Dépendances : {detail.requirements.join(", ")}; les dépendances
              exactes sont résolues par le gestionnaire avant confirmation.
            </p>
            <pre className="tool-output">{detail.example}</pre>
            <div className="platforms">
              <Button
                className="secondary"
                onClick={() =>
                  void navigator.clipboard
                    .writeText(detail.example)
                    .then(() => setMessage("Commande copiée."))
                    .catch(error)
                }
              >
                Copier
              </Button>
              <Button
                className="secondary"
                onClick={() =>
                  void invoke("toolbox_link", {
                    id: detail.id,
                    documentation: false,
                  }).catch(error)
                }
              >
                <ExternalLink size={14} />
                Site officiel
              </Button>
              <Button
                className="secondary"
                onClick={() =>
                  void invoke("toolbox_link", {
                    id: detail.id,
                    documentation: true,
                  }).catch(error)
                }
              >
                Documentation
              </Button>
              {status(detail.id)?.installed && (
                <Button
                  className="primary"
                  disabled={busy}
                  onClick={() => void openTerminal(detail)}
                >
                  Lancer dans cet environnement
                </Button>
              )}
              {(current?.os === "linux"
                ? detail.methods.some((m) =>
                    ["apt", "pipx", "cargo", "git"].includes(m),
                  )
                : detail.methods.some((m) =>
                    ["winget", "scoop", "choco"].includes(m),
                  )) && (
                <>
                  <Button
                    className="secondary"
                    disabled={busy}
                    onClick={() => void plan(detail, "install")}
                  >
                    <Download size={14} />
                    Préparer l’installation
                  </Button>
                  {status(detail.id)?.installed && (
                    <Button
                      className="secondary"
                      disabled={busy}
                      onClick={() => void plan(detail, "uninstall")}
                    >
                      Désinstaller…
                    </Button>
                  )}
                </>
              )}
            </div>
            {detail.id === "wsl" && (
              <Button
                className="secondary"
                onClick={() => {
                  detailDialog.current?.close();
                  location.hash = "#environnements";
                }}
              >
                Configurer WSL2 et Kali
              </Button>
            )}
            {message && <p role="status">{message}</p>}
            <h3>Historique</h3>
            {jobs
              .filter((j) => j.tool === detail.id)
              .map((j) => (
                <p key={j.id}>
                  {j.environment} · {j.action} · {j.status}
                </p>
              ))}
            <Button
              className="secondary"
              onClick={() => detailDialog.current?.close()}
            >
              Fermer
            </Button>
          </>
        )}
      </dialog>
      <dialog
        ref={confirm}
        className="page-search pane toolkit-dialog"
        onClose={() => setPending(undefined)}
      >
        {pending && (
          <>
            <h2>Confirmer : {pending.action}</h2>
            <p>
              {pending.environment} · {pending.manager} ·{" "}
              {pending.privileged
                ? "Droits élevés nécessaires"
                : "Permissions du compte courant"}
            </p>
            <pre className="tool-output">
              {pending.program +
                "\n" +
                pending.args.map((a) => JSON.stringify(a)).join(" ")}
            </pre>
            <p>{pending.explanation}</p>
            <p>Dépendances : {pending.dependencies.join(", ")}</p>
            {pending.action.startsWith("distro-delete:") && (
              <label className="field">
                Recopier le nom exact de la distribution
                <Input
                  value={typedName}
                  onChange={(e) => setTypedName(e.target.value)}
                />
              </label>
            )}
            {message && <p role="alert">{message}</p>}
            <div className="platforms">
              <Button
                className="secondary"
                disabled={busy}
                onClick={() => confirm.current?.close()}
              >
                Annuler
              </Button>
              <Button
                className="primary"
                disabled={
                  busy ||
                  (pending.action.startsWith("distro-delete:") &&
                    typedName !== pending.args[pending.args.length - 1])
                }
                onClick={() => void execute()}
              >
                Confirmer et exécuter
              </Button>
            </div>
          </>
        )}
      </dialog>
    </div>
  );
}
