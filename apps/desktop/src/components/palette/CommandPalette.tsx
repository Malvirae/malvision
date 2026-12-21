import { useEffect, useMemo, useRef, useState } from "react";
import {
  Activity,
  Code2,
  Database,
  Folder,
  Hash,
  Lock,
  Monitor,
  MonitorCheck,
  Plus,
  RefreshCw,
  Search,
  Settings,
  Upload,
} from "lucide-react";
import { usePaletteFocusRestore } from "../../hooks/usePaletteFocusRestore";
import { useSpotlight } from "../../hooks/useSpotlight";
import { formatHostPort } from "../../lib/protocols";
import { compareConnections, compareFolders } from "../../utils/sortNames";
import type { MergedConnection, MergedFolder, SessionTab, Snippet } from "../../types/models";
import { ProtocolBadge } from "../ui/Badge";

interface PaletteItem {
  id: string;
  group: "Sessions ouvertes" | "Connexions" | "Dossiers" | "Tags" | "Snippets" | "Actions";
  title: string;
  subtitle?: string;
  searchExtra?: string;
  icon?: React.ReactNode;
  connection?: MergedConnection;
  onExecute: () => void;
}

interface CommandPaletteProps {
  open: boolean;
  sessions: SessionTab[];
  connections: MergedConnection[];
  folders: MergedFolder[];
  snippets: Snippet[];
  onClose: () => void;
  onFocusSession: (sessionId: string) => void;
  onLaunchConnection: (item: MergedConnection) => void;
  onSelectFolder: (folderId: string) => void;
  onSelectTag: (tagName: string) => void;
  onCopySnippet: (snippet: Snippet) => void;
  onNewConnection: () => void;
  onToggleTheme: () => void;
  onOpenVaults: () => void;
  onLockAllVaults: () => void;
  onImportV1: () => void;
  onOpenNetworkDiag: () => void;
  onRefreshProbes: () => void;
  onOpenSettings: () => void;
}

export function CommandPalette({
  open,
  sessions,
  connections,
  folders,
  snippets,
  onClose,
  onFocusSession,
  onLaunchConnection,
  onSelectFolder,
  onSelectTag,
  onCopySnippet,
  onNewConnection,
  onToggleTheme,
  onOpenVaults,
  onLockAllVaults,
  onImportV1,
  onOpenNetworkDiag,
  onRefreshProbes,
  onOpenSettings,
}: CommandPaletteProps) {
  const [query, setQuery] = useState("");
  const [activeIndex, setActiveIndex] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);
  const dialogRef = useRef<HTMLDivElement>(null);
  const spotlight = useSpotlight();
  const focusCtl = usePaletteFocusRestore(open, inputRef, dialogRef);

  useEffect(() => {
    if (open) {
      setQuery("");
      setActiveIndex(0);
    }
  }, [open]);

  const allItems = useMemo<PaletteItem[]>(() => {
    const sessionItems: PaletteItem[] = sessions
      .filter((s) => s.window_label === "main")
      .map((s) => ({
        id: `sess-${s.session_id}`,
        group: "Sessions ouvertes",
        title: s.title,
        subtitle: formatHostPort(s.host, s.protocol, s.port),
        icon: <MonitorCheck className="w-3.5 h-3.5 text-emerald-400" />,
        onExecute: () => onFocusSession(s.session_id),
      }));

    const connItems: PaletteItem[] = connections
      .slice()
      .sort(compareConnections)
      .map((c) => ({
      id: `conn-${c.connection.id}`,
      group: "Connexions",
      title: c.connection.name,
      subtitle: formatHostPort(c.connection.host, c.connection.protocol, c.connection.port),
      searchExtra: c.tag_names.map((t) => `${t} #${t}`).join(" "),
      connection: c,
      onExecute: () => onLaunchConnection(c),
    }));

    const tagCounts = new Map<string, { display: string; count: number }>();
    for (const c of connections) {
      for (const t of c.tag_names) {
        const key = t.toLowerCase();
        const prev = tagCounts.get(key);
        if (prev) prev.count += 1;
        else tagCounts.set(key, { display: t, count: 1 });
      }
    }
    const tagItems: PaletteItem[] = Array.from(tagCounts.values()).map((t) => ({
      id: `tag-${t.display}`,
      group: "Tags",
      title: `#${t.display}`,
      subtitle: `Filtrer le Cockpit (${t.count} connexion${t.count > 1 ? "s" : ""})`,
      searchExtra: t.display,
      icon: <Hash className="w-3.5 h-3.5 text-[var(--accent-hover)]" />,
      onExecute: () => onSelectTag(t.display),
    }));

    const folderItems: PaletteItem[] = folders
      .slice()
      .sort(compareFolders)
      .map((f) => ({
      id: `folder-${f.folder.id}`,
      group: "Dossiers",
      title: f.folder.name,
      subtitle: f.vault_name || (f.source_vault_kind === "shared" ? "Dossier partagé" : "Dossier personnel"),
      icon: <Folder className="w-3.5 h-3.5 text-[var(--accent-hover)]" />,
      onExecute: () => onSelectFolder(f.folder.id),
    }));

    const snippetItems: PaletteItem[] = snippets.map((s) => ({
      id: `snip-${s.id}`,
      group: "Snippets",
      title: s.name,
      subtitle: s.command,
      icon: <Code2 className="w-3.5 h-3.5 text-emerald-400" />,
      onExecute: () => onCopySnippet(s),
    }));

    const actions: PaletteItem[] = [
      {
        id: "act-new-conn",
        group: "Actions",
        title: "Nouvelle connexion",
        subtitle: "Ctrl+N",
        icon: <Plus className="w-3.5 h-3.5 text-[var(--accent-hover)]" />,
        onExecute: onNewConnection,
      },
      {
        id: "act-theme",
        group: "Actions",
        title: "Basculer le thème (Obsidienne / Clair)",
        icon: <Monitor className="w-3.5 h-3.5" />,
        onExecute: onToggleTheme,
      },
      {
        id: "act-vaults",
        group: "Actions",
        title: "Gérer les coffres",
        icon: <Database className="w-3.5 h-3.5" />,
        onExecute: onOpenVaults,
      },
      {
        id: "act-lock-all",
        group: "Actions",
        title: "Verrouiller Malvision",
        subtitle: "Ctrl+Shift+L",
        icon: <Lock className="w-3.5 h-3.5 text-amber-400" />,
        onExecute: onLockAllVaults,
      },
      {
        id: "act-import-v1",
        group: "Actions",
        title: "Importer une base Malvision v1",
        icon: <Upload className="w-3.5 h-3.5 text-emerald-400" />,
        onExecute: onImportV1,
      },
      {
        id: "act-net-diag",
        group: "Actions",
        title: "Diagnostic réseau…",
        subtitle: "Ping ICMP, scan ports TCP, DNS, traceroute",
        icon: <Activity className="w-3.5 h-3.5 text-emerald-400" />,
        onExecute: onOpenNetworkDiag,
      },
      {
        id: "act-net-refresh",
        group: "Actions",
        title: "Actualiser tous les statuts UP/DOWN",
        icon: <RefreshCw className="w-3.5 h-3.5 text-sky-400" />,
        onExecute: onRefreshProbes,
      },
      {
        id: "act-settings",
        group: "Actions",
        title: "Ouvrir les paramètres",
        subtitle: "Ctrl+,",
        icon: <Settings className="w-3.5 h-3.5" />,
        onExecute: onOpenSettings,
      },
    ];

    return [...sessionItems, ...connItems, ...folderItems, ...tagItems, ...snippetItems, ...actions];
  }, [
    sessions,
    connections,
    folders,
    snippets,
    onFocusSession,
    onLaunchConnection,
    onSelectFolder,
    onSelectTag,
    onCopySnippet,
    onNewConnection,
    onToggleTheme,
    onOpenVaults,
    onLockAllVaults,
    onImportV1,
    onOpenNetworkDiag,
    onRefreshProbes,
    onOpenSettings,
  ]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return allItems.slice(0, 18);
    const bareQ = q.startsWith("#") ? q.slice(1) : q;
    return allItems
      .map((item) => {
        const hay = `${item.title} ${item.subtitle ?? ""} ${item.searchExtra ?? ""} ${item.group}`.toLowerCase();
        if (hay.includes(q) || (bareQ.length > 0 && hay.includes(bareQ))) {
          return { item, score: item.title.toLowerCase().startsWith(q) ? 3 : 2 };
        }
        let qi = 0;
        for (let i = 0; i < hay.length && qi < bareQ.length; i += 1) {
          if (hay[i] === bareQ[qi]) qi += 1;
        }
        return bareQ.length > 0 && qi === bareQ.length ? { item, score: 1 } : null;
      })
      .filter((x): x is { item: PaletteItem; score: number } => Boolean(x))
      .sort((a, b) => b.score - a.score)
      .slice(0, 20)
      .map((x) => x.item);
  }, [allItems, query]);

  useEffect(() => {
    setActiveIndex(0);
  }, [query]);

  if (!open) return null;

  const execute = (item: PaletteItem | undefined) => {
    if (!item) return;
    focusCtl.markExecuted();
    onClose();
    item.onExecute();
  };

  return (
    <div
      className="glass-backdrop-in fixed inset-0 z-[90] flex items-start justify-center pt-[13vh] bg-black/45 backdrop-blur-md px-4"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        ref={dialogRef}
        onMouseMove={spotlight.onMouseMove}
        onMouseLeave={spotlight.onMouseLeave}
        className="lg-modal spotlight-card glass-modal-in w-full max-w-2xl rounded-[24px] overflow-hidden"
      >
        <div className="relative z-10 flex items-center gap-2.5 px-4 py-3.5 border-b border-[var(--border-subtle)]">
          <Search className="w-4 h-4 text-[var(--text-muted)]" />
          <input
            ref={inputRef}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "ArrowDown") {
                e.preventDefault();
                setActiveIndex((i) => Math.min(filtered.length - 1, i + 1));
              } else if (e.key === "ArrowUp") {
                e.preventDefault();
                setActiveIndex((i) => Math.max(0, i - 1));
              } else if (e.key === "Enter") {
                e.preventDefault();
                execute(filtered[activeIndex]);
              } else if (e.key === "Escape") {
                e.preventDefault();
                onClose();
              }
            }}
            placeholder="Rechercher une connexion, un dossier, un snippet ou une action…"
            className="flex-1 bg-transparent text-sm text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
          />
          <kbd>Esc</kbd>
        </div>

        <div className="relative z-10 max-h-96 overflow-y-auto p-2 flex flex-col gap-0.5">
          {filtered.length === 0 ? (
            <div className="py-10 text-center text-xs text-[var(--text-muted)]">
              Aucun résultat pour « {query} ».
            </div>
          ) : (
            filtered.map((item, idx) => {
              const active = idx === activeIndex;
              return (
                <button
                  key={item.id}
                  type="button"
                  onMouseEnter={() => setActiveIndex(idx)}
                  onClick={() => execute(item)}
                  className={`motion-fast relative w-full flex items-center gap-3 px-3 py-2 rounded-xl text-left cursor-pointer ${
                    active
                      ? "bg-[var(--accent-soft)] text-[var(--text-primary)] shadow-[inset_0_1px_0_var(--glass-highlight)]"
                      : "text-[var(--text-secondary)] hover:bg-[var(--lg-card-hover-bg)]"
                  }`}
                >
                  {item.connection ? (
                    <ProtocolBadge protocol={item.connection.connection.protocol} compact />
                  ) : (
                    item.icon
                  )}
                  <span className="text-xs font-medium text-[var(--text-primary)] truncate">
                    {item.title}
                  </span>
                  {item.subtitle && (
                    <span className="font-mono-code text-[11px] text-[var(--text-muted)] truncate flex-1">
                      {item.subtitle}
                    </span>
                  )}
                  <span className="ml-auto text-[10px] text-[var(--text-muted)] shrink-0">
                    {item.group}
                  </span>
                </button>
              );
            })
          )}
        </div>
      </div>
    </div>
  );
}
