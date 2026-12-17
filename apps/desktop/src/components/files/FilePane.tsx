import {
  forwardRef,
  useEffect,
  useMemo,
  useRef,
  useState,
  type DragEvent,
  type KeyboardEvent,
  type MouseEvent,
} from "react";
import type { FileEntry } from "../../types/models";
import { FileContextMenu } from "./FileContextMenu";
import { FilePaneTable } from "./FilePaneTable";
import { FilePaneToolbar } from "./FilePaneToolbar";
import {
  buildPathBreadcrumbs,
  parentLocalPath,
  parentRemotePath,
  sortFileEntries,
  type FileSortDirection,
  type FileSortField,
} from "./fileUtils";

interface FilePaneProps {
  side: "local" | "remote";
  title: string;
  currentPath: string;
  entries: FileEntry[];
  loading: boolean;
  disabled?: boolean;
  drives?: string[];
  externalDropHighlight?: boolean;
  onNavigate: (path: string) => void;
  onRefresh: () => void;
  onCreateFolder: (name: string) => Promise<void>;
  onRename: (entry: FileEntry, newName: string) => Promise<void>;
  onDelete: (entries: FileEntry[]) => Promise<void>;
  onTransfer: (entries: FileEntry[]) => void;
  onEditInline?: (entry: FileEntry) => void;
  onEditExternal?: (entry: FileEntry) => void;
  onCopyPath: (entry: FileEntry) => void;
  onDropFromOtherPane: (rawPayload: string) => void;
}

const DRAG_MIME = "application/x-malvision-files";

export const FilePane = forwardRef<HTMLDivElement, FilePaneProps>(function FilePane(
  {
    side,
    title,
    currentPath,
    entries,
    loading,
    disabled = false,
    drives = [],
    externalDropHighlight = false,
    onNavigate,
    onRefresh,
    onCreateFolder,
    onRename,
    onDelete,
    onTransfer,
    onEditInline,
    onEditExternal,
    onCopyPath,
    onDropFromOtherPane,
  },
  ref,
) {
  const [selectedPaths, setSelectedPaths] = useState<Set<string>>(new Set());
  const [anchorIdx, setAnchorIdx] = useState<number | null>(null);
  const [filter, setFilter] = useState("");
  const [sortField, setSortField] = useState<FileSortField>("name");
  const [sortDir, setSortDir] = useState<FileSortDirection>("asc");
  const [editingPath, setEditingPath] = useState(false);
  const [pathDraft, setPathDraft] = useState(currentPath);
  const [inlineAction, setInlineAction] = useState<
    | { kind: "mkdir"; value: string }
    | { kind: "rename"; entry: FileEntry; value: string }
    | { kind: "delete"; entries: FileEntry[] }
    | null
  >(null);
  const [menu, setMenu] = useState<{ x: number; y: number } | null>(null);
  const [internalDragOver, setInternalDragOver] = useState(false);
  const pathInputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    setPathDraft(currentPath);
    setSelectedPaths(new Set());
    setAnchorIdx(null);
  }, [currentPath]);

  const sortedFiltered = useMemo(() => {
    const q = filter.trim().toLowerCase();
    const filtered = q ? entries.filter((e) => e.name.toLowerCase().includes(q)) : entries;
    return sortFileEntries(filtered, sortField, sortDir);
  }, [entries, filter, sortField, sortDir]);

  const selectedEntries = useMemo(
    () => sortedFiltered.filter((e) => selectedPaths.has(e.path)),
    [sortedFiltered, selectedPaths],
  );

  const breadcrumbs = useMemo(
    () => buildPathBreadcrumbs(currentPath, side === "remote"),
    [currentPath, side],
  );

  const goParent = () => {
    if (disabled) return;
    onNavigate(side === "remote" ? parentRemotePath(currentPath) : parentLocalPath(currentPath));
  };

  const toggleSort = (field: FileSortField) => {
    if (sortField === field) {
      setSortDir((d) => (d === "asc" ? "desc" : "asc"));
    } else {
      setSortField(field);
      setSortDir("asc");
    }
  };

  const handleRowClick = (idx: number, entry: FileEntry, e: MouseEvent) => {
    if (e.shiftKey && anchorIdx !== null) {
      const start = Math.min(anchorIdx, idx);
      const end = Math.max(anchorIdx, idx);
      const next = new Set(e.ctrlKey || e.metaKey ? selectedPaths : []);
      for (let i = start; i <= end; i += 1) {
        const item = sortedFiltered[i];
        if (item) next.add(item.path);
      }
      setSelectedPaths(next);
      return;
    }
    if (e.ctrlKey || e.metaKey) {
      const next = new Set(selectedPaths);
      if (next.has(entry.path)) next.delete(entry.path);
      else next.add(entry.path);
      setSelectedPaths(next);
      setAnchorIdx(idx);
      return;
    }
    setSelectedPaths(new Set([entry.path]));
    setAnchorIdx(idx);
  };

  const handleRowContext = (idx: number, entry: FileEntry, e: MouseEvent) => {
    e.preventDefault();
    e.stopPropagation();
    if (!selectedPaths.has(entry.path)) {
      setSelectedPaths(new Set([entry.path]));
      setAnchorIdx(idx);
    }
    setMenu({ x: e.clientX, y: e.clientY });
  };

  const handleKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    if (disabled) return;
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "l") {
      e.preventDefault();
      setEditingPath(true);
      setTimeout(() => pathInputRef.current?.select(), 10);
      return;
    }
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement) return;
    if (e.key === "F5") {
      e.preventDefault();
      onRefresh();
    } else if (e.key === "Backspace") {
      e.preventDefault();
      goParent();
    } else if (e.key === "Enter" && selectedEntries.length === 1) {
      const first = selectedEntries[0];
      if (first?.is_dir) onNavigate(first.path);
      else if (first) onTransfer([first]);
    } else if (e.key === "F2" && selectedEntries.length === 1 && selectedEntries[0]) {
      e.preventDefault();
      setInlineAction({
        kind: "rename",
        entry: selectedEntries[0],
        value: selectedEntries[0].name,
      });
    } else if (e.key === "Delete" && selectedEntries.length > 0) {
      e.preventDefault();
      setInlineAction({ kind: "delete", entries: selectedEntries });
    }
  };

  const submitInline = async () => {
    if (!inlineAction) return;
    const act = inlineAction;
    setInlineAction(null);
    if (act.kind === "mkdir" && act.value.trim()) {
      await onCreateFolder(act.value.trim());
    } else if (act.kind === "rename" && act.value.trim() && act.value.trim() !== act.entry.name) {
      await onRename(act.entry, act.value.trim());
    } else if (act.kind === "delete") {
      await onDelete(act.entries);
    }
  };

  const handleDragStart = (e: DragEvent, entry: FileEntry) => {
    const items = selectedPaths.has(entry.path) && selectedEntries.length > 0 ? selectedEntries : [entry];
    e.dataTransfer.effectAllowed = "copy";
    e.dataTransfer.setData(DRAG_MIME, JSON.stringify({ side, entries: items }));
  };

  const showDropBorder = internalDragOver || externalDropHighlight;

  return (
    <div
      ref={ref}
      tabIndex={0}
      onKeyDown={handleKeyDown}
      onDragOver={(e) => {
        if (!disabled && e.dataTransfer.types.includes(DRAG_MIME)) {
          e.preventDefault();
          e.dataTransfer.dropEffect = "copy";
          setInternalDragOver(true);
        }
      }}
      onDragLeave={() => setInternalDragOver(false)}
      onDrop={(e) => {
        setInternalDragOver(false);
        const raw = e.dataTransfer.getData(DRAG_MIME);
        if (raw && !disabled) {
          e.preventDefault();
          onDropFromOtherPane(raw);
        }
      }}
      className={`flex-1 min-w-0 min-h-0 flex flex-col bg-[var(--bg-app)] outline-none relative transition-colors ${
        showDropBorder ? "ring-2 ring-inset ring-[var(--accent)] bg-[var(--accent-soft)]/20" : ""
      }`}
    >
      <FilePaneToolbar
        side={side}
        title={title}
        currentPath={currentPath}
        drives={drives}
        breadcrumbs={breadcrumbs}
        disabled={disabled}
        loading={loading}
        editingPath={editingPath}
        pathDraft={pathDraft}
        pathInputRef={pathInputRef}
        filter={filter}
        selectedCount={selectedEntries.length}
        totalCount={sortedFiltered.length}
        onStartEditPath={() => {
          setEditingPath(true);
          setTimeout(() => pathInputRef.current?.select(), 10);
        }}
        onCancelEditPath={() => setEditingPath(false)}
        onPathDraftChange={setPathDraft}
        onNavigate={onNavigate}
        onGoParent={goParent}
        onNewFolder={() => setInlineAction({ kind: "mkdir", value: "nouveau-dossier" })}
        onRefresh={onRefresh}
        onFilterChange={setFilter}
      />

      {inlineAction && (
        <div className="shrink-0 px-2.5 py-1.5 border-b border-[var(--border-strong)] bg-[var(--bg-surface)] flex items-center gap-2 text-xs">
          {inlineAction.kind === "delete" ? (
            <>
              <span className="text-rose-400 flex-1 truncate">
                Supprimer définitivement {inlineAction.entries.length} élément(s) ?
              </span>
              <button
                type="button"
                onClick={() => void submitInline()}
                className="px-2 py-0.5 rounded bg-rose-600 text-white text-[11px] font-medium cursor-pointer"
              >
                Supprimer
              </button>
            </>
          ) : (
            <>
              <span className="text-[var(--text-secondary)] shrink-0">
                {inlineAction.kind === "mkdir" ? "Nouveau dossier :" : "Renommer :"}
              </span>
              <input
                autoFocus
                value={inlineAction.value}
                onChange={(e) =>
                  setInlineAction({ ...inlineAction, value: e.target.value })
                }
                onKeyDown={(e) => {
                  if (e.key === "Enter") void submitInline();
                  else if (e.key === "Escape") setInlineAction(null);
                }}
                className="flex-1 h-6 px-2 rounded bg-[var(--bg-input)] border border-[var(--accent)] text-xs text-[var(--text-primary)] focus:outline-none"
              />
              <button
                type="button"
                onClick={() => void submitInline()}
                className="px-2 py-0.5 rounded bg-[var(--accent)] text-white text-[11px] font-medium cursor-pointer"
              >
                Valider
              </button>
            </>
          )}
          <button
            type="button"
            onClick={() => setInlineAction(null)}
            className="px-2 py-0.5 rounded bg-[var(--bg-surface-hover)] text-[var(--text-secondary)] text-[11px] cursor-pointer"
          >
            Annuler
          </button>
        </div>
      )}

      <FilePaneTable
        side={side}
        entries={sortedFiltered}
        selectedPaths={selectedPaths}
        loading={loading}
        disabled={disabled}
        sortField={sortField}
        sortDir={sortDir}
        onToggleSort={toggleSort}
        onDragStart={handleDragStart}
        onRowClick={handleRowClick}
        onRowDoubleClick={(entry) => {
          if (entry.is_dir) onNavigate(entry.path);
          else onTransfer([entry]);
        }}
        onRowContext={handleRowContext}
        onBackgroundContext={(e) => setMenu({ x: e.clientX, y: e.clientY })}
      />

      {menu && (
        <FileContextMenu
          x={menu.x}
          y={menu.y}
          side={side}
          selectedEntries={selectedEntries}
          onClose={() => setMenu(null)}
          onTransfer={onTransfer}
          onEditInline={onEditInline}
          onEditExternal={onEditExternal}
          onRename={(entry) =>
            setInlineAction({ kind: "rename", entry, value: entry.name })
          }
          onDelete={(targets) => setInlineAction({ kind: "delete", entries: targets })}
          onCopyPath={onCopyPath}
          onNewFolder={() => setInlineAction({ kind: "mkdir", value: "nouveau-dossier" })}
        />
      )}
    </div>
  );
});
