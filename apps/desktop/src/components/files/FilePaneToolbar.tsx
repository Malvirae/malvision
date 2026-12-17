import type { RefObject } from "react";
import {
  ArrowUp,
  ChevronRight,
  FolderPlus,
  HardDrive,
  RefreshCw,
  Search,
  Server,
} from "lucide-react";
import type { PathSegment } from "./fileUtils";

interface FilePaneToolbarProps {
  side: "local" | "remote";
  title: string;
  currentPath: string;
  drives: string[];
  breadcrumbs: PathSegment[];
  disabled: boolean;
  loading: boolean;
  editingPath: boolean;
  pathDraft: string;
  pathInputRef: RefObject<HTMLInputElement | null>;
  filter: string;
  selectedCount: number;
  totalCount: number;
  onStartEditPath: () => void;
  onCancelEditPath: () => void;
  onPathDraftChange: (val: string) => void;
  onNavigate: (path: string) => void;
  onGoParent: () => void;
  onNewFolder: () => void;
  onRefresh: () => void;
  onFilterChange: (val: string) => void;
}

export function FilePaneToolbar({
  side,
  title,
  currentPath,
  drives,
  breadcrumbs,
  disabled,
  loading,
  editingPath,
  pathDraft,
  pathInputRef,
  filter,
  selectedCount,
  totalCount,
  onStartEditPath,
  onCancelEditPath,
  onPathDraftChange,
  onNavigate,
  onGoParent,
  onNewFolder,
  onRefresh,
  onFilterChange,
}: FilePaneToolbarProps) {
  return (
    <>
      <div className="h-9 shrink-0 px-2.5 border-b border-[var(--border-subtle)] bg-[var(--bg-sidebar)] flex items-center gap-1.5">
        <span className="inline-flex items-center gap-1 text-[11px] font-semibold text-[var(--text-secondary)] shrink-0">
          {side === "local" ? (
            <HardDrive className="w-3.5 h-3.5 text-sky-400" />
          ) : (
            <Server className="w-3.5 h-3.5 text-emerald-400" />
          )}
          {title}
        </span>

        {side === "local" && drives.length > 0 && (
          <select
            value={
              drives.find((d) => currentPath.toUpperCase().startsWith(d.toUpperCase())) ??
              drives[0]
            }
            onChange={(e) => onNavigate(e.target.value)}
            className="h-6 px-1.5 rounded bg-[var(--bg-input)] border border-[var(--border-subtle)] text-[11px] font-mono-code text-[var(--text-primary)] focus:outline-none"
          >
            {drives.map((d) => (
              <option key={d} value={d}>
                {d}
              </option>
            ))}
          </select>
        )}

        <button
          type="button"
          disabled={disabled}
          onClick={onGoParent}
          title="Dossier parent (Retour arrière)"
          className="h-6 w-6 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] disabled:opacity-40 cursor-pointer shrink-0"
        >
          <ArrowUp className="w-3.5 h-3.5" />
        </button>

        {editingPath ? (
          <input
            ref={pathInputRef}
            autoFocus
            value={pathDraft}
            onChange={(e) => onPathDraftChange(e.target.value)}
            onBlur={onCancelEditPath}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                onCancelEditPath();
                if (pathDraft.trim()) onNavigate(pathDraft.trim());
              } else if (e.key === "Escape") {
                onCancelEditPath();
                onPathDraftChange(currentPath);
              }
            }}
            className="flex-1 min-w-0 h-6 px-2 rounded bg-[var(--bg-input)] border border-[var(--accent)] font-mono-code text-[11px] text-[var(--text-primary)] focus:outline-none"
          />
        ) : (
          <div
            onClick={onStartEditPath}
            title="Cliquer ou Ctrl+L pour saisir un chemin"
            className="flex-1 min-w-0 h-6 px-2 rounded bg-[var(--bg-input)] border border-[var(--border-subtle)] flex items-center gap-0.5 overflow-x-auto cursor-text"
          >
            {breadcrumbs.map((seg, i) => (
              <span key={seg.path} className="inline-flex items-center gap-0.5 shrink-0">
                {i > 0 && <ChevronRight className="w-3 h-3 text-[var(--text-muted)]" />}
                <button
                  type="button"
                  onClick={(ev) => {
                    ev.stopPropagation();
                    if (!disabled) onNavigate(seg.path);
                  }}
                  className="px-1 rounded text-[11px] font-mono-code text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
                >
                  {seg.label}
                </button>
              </span>
            ))}
          </div>
        )}

        <button
          type="button"
          disabled={disabled}
          onClick={onNewFolder}
          title="Nouveau dossier"
          className="h-6 w-6 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] disabled:opacity-40 cursor-pointer shrink-0"
        >
          <FolderPlus className="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          disabled={disabled}
          onClick={onRefresh}
          title="Actualiser (F5)"
          className="h-6 w-6 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] disabled:opacity-40 cursor-pointer shrink-0"
        >
          <RefreshCw className={`w-3.5 h-3.5 ${loading ? "animate-spin" : ""}`} />
        </button>
      </div>

      <div className="h-7 shrink-0 px-2.5 border-b border-[var(--border-subtle)] bg-[var(--bg-app)] flex items-center gap-2">
        <Search className="w-3 h-3 text-[var(--text-muted)] shrink-0" />
        <input
          value={filter}
          onChange={(e) => onFilterChange(e.target.value)}
          placeholder="Filtrer ce dossier…"
          className="flex-1 bg-transparent text-[11px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
        />
        <span className="text-[10px] text-[var(--text-muted)] tabular-nums shrink-0">
          {selectedCount > 0 ? `${selectedCount} / ${totalCount}` : `${totalCount} éléments`}
        </span>
      </div>
    </>
  );
}
