import type { DragEvent, MouseEvent } from "react";
import { File as FileIcon, Folder } from "lucide-react";
import type { FileEntry } from "../../types/models";
import {
  formatBytes,
  formatFileDate,
  type FileSortDirection,
  type FileSortField,
} from "./fileUtils";

interface FilePaneTableProps {
  side: "local" | "remote";
  entries: FileEntry[];
  selectedPaths: Set<string>;
  loading: boolean;
  disabled: boolean;
  sortField: FileSortField;
  sortDir: FileSortDirection;
  onToggleSort: (field: FileSortField) => void;
  onDragStart: (e: DragEvent, entry: FileEntry) => void;
  onRowClick: (idx: number, entry: FileEntry, e: MouseEvent) => void;
  onRowDoubleClick: (entry: FileEntry) => void;
  onRowContext: (idx: number, entry: FileEntry, e: MouseEvent) => void;
  onBackgroundContext: (e: MouseEvent) => void;
}

export function FilePaneTable({
  side,
  entries,
  selectedPaths,
  loading,
  disabled,
  sortField,
  sortDir,
  onToggleSort,
  onDragStart,
  onRowClick,
  onRowDoubleClick,
  onRowContext,
  onBackgroundContext,
}: FilePaneTableProps) {
  return (
    <div
      className="flex-1 min-h-0 overflow-y-auto select-none"
      onContextMenu={(e) => {
        e.preventDefault();
        if (!disabled) onBackgroundContext(e);
      }}
    >
      <table className="w-full border-collapse text-xs">
        <thead className="sticky top-0 z-10 bg-[var(--bg-sidebar)] border-b border-[var(--border-subtle)] text-[10px] uppercase tracking-wider text-[var(--text-muted)]">
          <tr>
            <th
              onClick={() => onToggleSort("name")}
              className="text-left font-medium px-2.5 py-1.5 cursor-pointer hover:text-[var(--text-primary)]"
            >
              Nom {sortField === "name" ? (sortDir === "asc" ? "↑" : "↓") : ""}
            </th>
            <th
              onClick={() => onToggleSort("size")}
              className="text-right font-medium px-2 py-1.5 w-24 cursor-pointer hover:text-[var(--text-primary)]"
            >
              Taille {sortField === "size" ? (sortDir === "asc" ? "↑" : "↓") : ""}
            </th>
            <th
              onClick={() => onToggleSort("modified")}
              className="text-right font-medium px-2 py-1.5 w-28 cursor-pointer hover:text-[var(--text-primary)]"
            >
              Modifié {sortField === "modified" ? (sortDir === "asc" ? "↑" : "↓") : ""}
            </th>
            {side === "remote" && (
              <th className="text-right font-medium px-2.5 py-1.5 w-24">Droits</th>
            )}
          </tr>
        </thead>
        <tbody>
          {entries.map((entry, idx) => {
            const selected = selectedPaths.has(entry.path);
            return (
              <tr
                key={entry.path}
                draggable={!disabled}
                onDragStart={(e) => onDragStart(e, entry)}
                onClick={(e) => onRowClick(idx, entry, e)}
                onDoubleClick={() => onRowDoubleClick(entry)}
                onContextMenu={(e) => onRowContext(idx, entry, e)}
                className={`h-7 border-b border-[var(--border-subtle)]/50 cursor-pointer ${
                  selected
                    ? "bg-[var(--accent-soft)] text-[var(--text-primary)]"
                    : "hover:bg-[var(--bg-surface-hover)] text-[var(--text-secondary)]"
                }`}
              >
                <td className="px-2.5 py-1 max-w-0">
                  <div className="flex items-center gap-2 min-w-0">
                    {entry.is_dir ? (
                      <Folder className="w-3.5 h-3.5 text-amber-400 shrink-0" />
                    ) : (
                      <FileIcon className="w-3.5 h-3.5 text-[var(--text-muted)] shrink-0" />
                    )}
                    <span className="truncate text-[var(--text-primary)]">{entry.name}</span>
                  </div>
                </td>
                <td className="px-2 py-1 text-right font-mono-code text-[11px] text-[var(--text-muted)] tabular-nums whitespace-nowrap">
                  {entry.is_dir ? "—" : formatBytes(entry.size)}
                </td>
                <td className="px-2 py-1 text-right font-mono-code text-[11px] text-[var(--text-muted)] tabular-nums whitespace-nowrap">
                  {formatFileDate(entry.modified_at)}
                </td>
                {side === "remote" && (
                  <td className="px-2.5 py-1 text-right font-mono-code text-[10px] text-[var(--text-muted)] whitespace-nowrap">
                    {entry.permissions ?? "—"}
                  </td>
                )}
              </tr>
            );
          })}
          {!loading && entries.length === 0 && (
            <tr>
              <td
                colSpan={side === "remote" ? 4 : 3}
                className="py-10 text-center text-xs text-[var(--text-muted)]"
              >
                Dossier vide
              </td>
            </tr>
          )}
        </tbody>
      </table>
    </div>
  );
}
