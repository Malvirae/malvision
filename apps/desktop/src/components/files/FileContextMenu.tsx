import { useEffect, useRef } from "react";
import {
  Copy,
  Download,
  ExternalLink,
  FileEdit,
  FolderPlus,
  Pencil,
  Trash2,
  Upload,
} from "lucide-react";
import type { FileEntry } from "../../types/models";

interface FileContextMenuProps {
  x: number;
  y: number;
  side: "local" | "remote";
  selectedEntries: FileEntry[];
  onClose: () => void;
  onTransfer: (entries: FileEntry[]) => void;
  onEditInline?: (entry: FileEntry) => void;
  onEditExternal?: (entry: FileEntry) => void;
  onRename: (entry: FileEntry) => void;
  onDelete: (entries: FileEntry[]) => void;
  onCopyPath: (entry: FileEntry) => void;
  onNewFolder: () => void;
}

export function FileContextMenu({
  x,
  y,
  side,
  selectedEntries,
  onClose,
  onTransfer,
  onEditInline,
  onEditExternal,
  onRename,
  onDelete,
  onCopyPath,
  onNewFolder,
}: FileContextMenuProps) {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const handlePointer = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) {
        onClose();
      }
    };
    const handleKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("mousedown", handlePointer);
    window.addEventListener("keydown", handleKey);
    return () => {
      window.removeEventListener("mousedown", handlePointer);
      window.removeEventListener("keydown", handleKey);
    };
  }, [onClose]);

  const single = selectedEntries.length === 1 ? selectedEntries[0] : null;
  const singleFile = single && !single.is_dir ? single : null;
  const hasSelection = selectedEntries.length > 0;
  const left = Math.min(x, window.innerWidth - 235);
  const top = Math.min(y, window.innerHeight - 280);

  return (
    <div
      ref={ref}
      style={{ left, top, boxShadow: "var(--shadow-popover)" }}
      className="fixed z-50 w-56 rounded-lg bg-[var(--bg-elevated)] border border-[var(--border-strong)] py-1 text-xs text-[var(--text-primary)] select-none"
    >
      {hasSelection && (
        <MenuItem
          icon={
            side === "local" ? (
              <Upload className="w-3.5 h-3.5 text-[var(--accent-hover)]" />
            ) : (
              <Download className="w-3.5 h-3.5 text-emerald-400" />
            )
          }
          label={
            side === "local"
              ? `Envoyer vers distant (${selectedEntries.length})`
              : `Télécharger en local (${selectedEntries.length})`
          }
          onClick={() => {
            onTransfer(selectedEntries);
            onClose();
          }}
        />
      )}

      {side === "remote" && singleFile && onEditInline && (
        <MenuItem
          icon={<FileEdit className="w-3.5 h-3.5 text-sky-400" />}
          label="Éditer dans Malvision"
          onClick={() => {
            onEditInline(singleFile);
            onClose();
          }}
        />
      )}

      {side === "remote" && singleFile && onEditExternal && (
        <MenuItem
          icon={<ExternalLink className="w-3.5 h-3.5 text-violet-400" />}
          label="Modifier avec l'app système"
          onClick={() => {
            onEditExternal(singleFile);
            onClose();
          }}
        />
      )}

      {hasSelection && <div className="my-1 border-t border-[var(--border-subtle)]" />}

      {single && (
        <>
          <MenuItem
            icon={<Pencil className="w-3.5 h-3.5" />}
            label="Renommer"
            shortcut="F2"
            onClick={() => {
              onRename(single);
              onClose();
            }}
          />
          <MenuItem
            icon={<Copy className="w-3.5 h-3.5" />}
            label="Copier le chemin"
            onClick={() => {
              onCopyPath(single);
              onClose();
            }}
          />
        </>
      )}

      <MenuItem
        icon={<FolderPlus className="w-3.5 h-3.5" />}
        label="Nouveau dossier"
        onClick={() => {
          onNewFolder();
          onClose();
        }}
      />

      {hasSelection && (
        <>
          <div className="my-1 border-t border-[var(--border-subtle)]" />
          <MenuItem
            icon={<Trash2 className="w-3.5 h-3.5 text-rose-400" />}
            label={`Supprimer (${selectedEntries.length})`}
            shortcut="Suppr"
            danger
            onClick={() => {
              onDelete(selectedEntries);
              onClose();
            }}
          />
        </>
      )}
    </div>
  );
}

function MenuItem({
  icon,
  label,
  shortcut,
  danger = false,
  onClick,
}: {
  icon: React.ReactNode;
  label: string;
  shortcut?: string;
  danger?: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`w-full px-3 py-1.5 flex items-center justify-between gap-2 text-left hover:bg-[var(--bg-surface-hover)] cursor-pointer ${
        danger ? "text-rose-400" : "text-[var(--text-primary)]"
      }`}
    >
      <span className="flex items-center gap-2 min-w-0 truncate">
        {icon}
        <span className="truncate">{label}</span>
      </span>
      {shortcut && <kbd className="text-[10px] text-[var(--text-muted)]">{shortcut}</kbd>}
    </button>
  );
}
