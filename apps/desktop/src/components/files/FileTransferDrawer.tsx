import { useState } from "react";
import { ArrowDown, ArrowUp, CheckCircle2, ChevronDown, ChevronUp, Trash2, X, XCircle } from "lucide-react";
import type { FileLogEntry, TransferProgressEvent } from "../../types/models";
import { Button } from "../ui/Button";
import { formatBytes, formatSpeed } from "./fileUtils";

interface FileTransferDrawerProps {
  open: boolean;
  transfers: TransferProgressEvent[];
  logs: FileLogEntry[];
  onToggleOpen: () => void;
  onCancelTransfer: (transferId: string) => void;
  onClearFinished: () => void;
}

export function FileTransferDrawer({
  open,
  transfers,
  logs,
  onToggleOpen,
  onCancelTransfer,
  onClearFinished,
}: FileTransferDrawerProps) {
  const [tab, setTab] = useState<"transfers" | "logs">("transfers");
  const activeCount = transfers.filter(
    (t) => t.status === "queued" || t.status === "running",
  ).length;

  return (
    <div className="shrink-0 border-t border-[var(--border-subtle)] bg-[var(--bg-sidebar)] flex flex-col">
      <div className="h-8 px-3 flex items-center justify-between gap-2 select-none">
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => {
              setTab("transfers");
              if (!open) onToggleOpen();
            }}
            className={`px-2 py-1 rounded text-[11px] font-medium cursor-pointer ${
              tab === "transfers" && open
                ? "bg-[var(--bg-surface)] text-[var(--text-primary)]"
                : "text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
            }`}
          >
            Transferts ({transfers.length})
            {activeCount > 0 && (
              <span className="ml-1.5 inline-block w-1.5 h-1.5 rounded-full bg-[var(--accent)] shadow-[0_0_6px_var(--accent)]" />
            )}
          </button>
          <button
            type="button"
            onClick={() => {
              setTab("logs");
              if (!open) onToggleOpen();
            }}
            className={`px-2 py-1 rounded text-[11px] font-medium cursor-pointer ${
              tab === "logs" && open
                ? "bg-[var(--bg-surface)] text-[var(--text-primary)]"
                : "text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
            }`}
          >
            Journal ({logs.length})
          </button>
        </div>

        <div className="flex items-center gap-1">
          {open && tab === "transfers" && transfers.length > 0 && (
            <Button
              size="xs"
              variant="ghost"
              icon={<Trash2 className="w-3 h-3" />}
              onClick={onClearFinished}
            >
              Effacer terminés
            </Button>
          )}
          <button
            type="button"
            onClick={onToggleOpen}
            className="h-6 w-6 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
            title={open ? "Replier" : "Déplier"}
          >
            {open ? <ChevronDown className="w-3.5 h-3.5" /> : <ChevronUp className="w-3.5 h-3.5" />}
          </button>
        </div>
      </div>

      {open && (
        <div className="h-44 overflow-y-auto border-t border-[var(--border-subtle)] bg-[var(--bg-app)] px-3 py-2">
          {tab === "transfers" ? (
            transfers.length === 0 ? (
              <div className="h-full flex items-center justify-center text-xs text-[var(--text-muted)]">
                Aucun transfert récent
              </div>
            ) : (
              <div className="flex flex-col gap-1.5">
                {transfers.map((t) => {
                  const pct =
                    t.total_bytes && t.total_bytes > 0
                      ? Math.min(100, Math.round((t.transferred_bytes / t.total_bytes) * 100))
                      : t.status === "completed"
                        ? 100
                        : 0;
                  const running = t.status === "running" || t.status === "queued";
                  return (
                    <div
                      key={t.transfer_id}
                      className="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-2.5 py-1.5 flex items-center gap-3 text-xs"
                    >
                      {t.direction === "upload" ? (
                        <ArrowUp className="w-3.5 h-3.5 text-[var(--accent-hover)] shrink-0" />
                      ) : (
                        <ArrowDown className="w-3.5 h-3.5 text-emerald-400 shrink-0" />
                      )}
                      <div className="flex-1 min-w-0">
                        <div className="flex items-center justify-between gap-2">
                          <span className="truncate font-medium text-[var(--text-primary)]">
                            {t.file_name}
                          </span>
                          <span className="font-mono-code text-[11px] text-[var(--text-muted)] shrink-0">
                            {running
                              ? `${pct}% · ${formatBytes(t.transferred_bytes)}${
                                  t.total_bytes ? ` / ${formatBytes(t.total_bytes)}` : ""
                                }${t.bytes_per_sec ? ` · ${formatSpeed(t.bytes_per_sec)}` : ""}`
                              : t.status === "completed"
                                ? `Terminé (${formatBytes(t.transferred_bytes)})`
                                : t.status === "cancelled"
                                  ? "Annulé"
                                  : `Échec : ${t.error ?? "erreur"}`}
                          </span>
                        </div>
                        <div className="mt-1 h-1 rounded-full bg-[var(--bg-input)] overflow-hidden">
                          <div
                            className={`h-full transition-[width,background-color] duration-150 ${
                              t.status === "failed"
                                ? "bg-rose-500"
                                : t.status === "cancelled"
                                  ? "bg-amber-500"
                                  : t.status === "completed"
                                    ? "bg-emerald-500"
                                    : "bg-[var(--accent)]"
                            }`}
                            style={{ width: `${pct}%` }}
                          />
                        </div>
                      </div>
                      {running ? (
                        <button
                          type="button"
                          onClick={() => onCancelTransfer(t.transfer_id)}
                          className="h-6 w-6 rounded inline-flex items-center justify-center text-rose-400 hover:bg-rose-500/10 cursor-pointer shrink-0"
                          title="Annuler le transfert"
                        >
                          <X className="w-3.5 h-3.5" />
                        </button>
                      ) : t.status === "completed" ? (
                        <CheckCircle2 className="w-3.5 h-3.5 text-emerald-400 shrink-0" />
                      ) : (
                        <XCircle className="w-3.5 h-3.5 text-rose-400 shrink-0" />
                      )}
                    </div>
                  );
                })}
              </div>
            )
          ) : logs.length === 0 ? (
            <div className="h-full flex items-center justify-center text-xs text-[var(--text-muted)]">
              Aucune entrée dans le journal
            </div>
          ) : (
            <div className="flex flex-col gap-0.5 font-mono-code text-[11px]">
              {logs.map((l, idx) => (
                <div key={`${l.timestamp}-${idx}`} className="flex items-start gap-2 leading-5">
                  <span className="text-[var(--text-muted)] shrink-0">
                    {new Date(l.timestamp).toLocaleTimeString("fr-FR")}
                  </span>
                  <span
                    className={
                      l.level === "error"
                        ? "text-rose-400"
                        : l.level === "warn"
                          ? "text-amber-400"
                          : "text-[var(--text-secondary)]"
                    }
                  >
                    {l.message}
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
