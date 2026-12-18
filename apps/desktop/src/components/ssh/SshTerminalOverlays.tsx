import type { RefObject } from "react";
import { ArrowDown, ArrowUp, KeyRound, RefreshCw, Search, X } from "lucide-react";
import type { SessionStatus } from "../../types/models";
import { Button } from "../ui/Button";

interface SshSearchBarProps {
  inputRef: RefObject<HTMLInputElement | null>;
  query: string;
  result: { index: number; count: number } | null;
  onQueryChange: (q: string) => void;
  onFindNext: () => void;
  onFindPrev: () => void;
  onClose: () => void;
}

export function SshSearchBar({
  inputRef,
  query,
  result,
  onQueryChange,
  onFindNext,
  onFindPrev,
  onClose,
}: SshSearchBarProps) {
  const hasQuery = query.length > 0;
  const count = result?.count ?? 0;
  const displayIndex = count > 0 && result && result.index >= 0 ? result.index + 1 : 0;

  return (
    <div
      className="animate-modal-in absolute top-3 right-4 z-20 flex items-center gap-1.5 rounded-lg bg-[var(--bg-elevated)] border border-[var(--border-strong)] px-2.5 py-1 text-xs"
      style={{ boxShadow: "var(--shadow-popover)" }}
    >
      <Search className="w-3.5 h-3.5 text-[var(--text-muted)] shrink-0" />
      <input
        ref={inputRef}
        value={query}
        onChange={(e) => onQueryChange(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            if (e.shiftKey) onFindPrev();
            else onFindNext();
          } else if (e.key === "Escape") {
            e.preventDefault();
            onClose();
          }
        }}
        placeholder="Rechercher dans le terminal…"
        className="w-44 bg-transparent text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
      />
      {hasQuery && (
        <span
          className={`font-mono-code text-[11px] px-1 shrink-0 ${
            count === 0 ? "text-rose-400" : "text-[var(--text-muted)]"
          }`}
        >
          {displayIndex} / {count}
        </span>
      )}
      <button
        type="button"
        onClick={onFindPrev}
        className="p-1 rounded hover:bg-[var(--bg-surface-hover)] text-[var(--text-secondary)] cursor-pointer"
        title="Précédent (Shift+Entrée)"
      >
        <ArrowUp className="w-3 h-3" />
      </button>
      <button
        type="button"
        onClick={onFindNext}
        className="p-1 rounded hover:bg-[var(--bg-surface-hover)] text-[var(--text-secondary)] cursor-pointer"
        title="Suivant (Entrée)"
      >
        <ArrowDown className="w-3 h-3" />
      </button>
      <button
        type="button"
        onClick={onClose}
        className="p-1 rounded hover:bg-[var(--bg-surface-hover)] text-[var(--text-muted)] cursor-pointer"
        title="Fermer (Échap)"
      >
        <X className="w-3 h-3" />
      </button>
    </div>
  );
}

interface SshDisconnectOverlayProps {
  status: SessionStatus;
  detail: string | null;
  needsPassphrase: boolean;
  passphraseInput: string;
  onPassphraseChange: (val: string) => void;
  onReconnect: () => void;
  onCloseSession?: () => void;
}

export function SshDisconnectOverlay({
  status,
  detail,
  needsPassphrase,
  passphraseInput,
  onPassphraseChange,
  onReconnect,
  onCloseSession,
}: SshDisconnectOverlayProps) {
  return (
    <div className="absolute inset-0 z-20 flex items-center justify-center bg-black/55 backdrop-blur-[1px] p-4">
      <div
        className="animate-modal-in w-full max-w-md rounded-xl bg-[var(--bg-elevated)] border border-[var(--border-strong)] p-5 flex flex-col gap-3 text-xs"
        style={{ boxShadow: "var(--shadow-popover)" }}
      >
        <div className="font-semibold text-sm text-[var(--text-primary)]">
          {status === "error" ? "Connexion SSH interrompue" : "Session SSH fermée"}
        </div>
        {detail && (
          <p className="text-[var(--text-secondary)] leading-relaxed break-words">{detail}</p>
        )}
        {needsPassphrase && (
          <div className="flex items-center gap-2">
            <KeyRound className="w-4 h-4 text-amber-400 shrink-0" />
            <input
              type="password"
              autoFocus
              value={passphraseInput}
              onChange={(e) => onPassphraseChange(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter" && passphraseInput) {
                  onReconnect();
                }
              }}
              placeholder="Phrase secrète de la clé privée…"
              className="flex-1 h-8 px-2.5 rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] text-xs text-[var(--text-primary)] focus:border-[var(--accent)] focus:outline-none"
            />
          </div>
        )}
        <div className="flex justify-end gap-2 pt-1">
          {onCloseSession && (
            <Button
              size="sm"
              variant="secondary"
              icon={<X className="w-3.5 h-3.5" />}
              onClick={onCloseSession}
            >
              Fermer
            </Button>
          )}
          <Button
            size="sm"
            variant="primary"
            icon={<RefreshCw className="w-3.5 h-3.5" />}
            onClick={onReconnect}
          >
            Reconnecter
          </Button>
        </div>
      </div>
    </div>
  );
}
