import { KeyRound, Lock, RefreshCw, X } from "lucide-react";
import type { SessionStatus } from "../../types/models";
import { Button } from "../ui/Button";

interface FileAuthOverlayProps {
  status: SessionStatus;
  statusDetail: string | null;
  needsPassphrase: boolean;
  needsPassword: boolean;
  secretInput: string;
  onSecretChange: (val: string) => void;
  onReconnect: () => void;
  onCloseSession?: () => void;
}

export function FileAuthOverlay({
  status,
  statusDetail,
  needsPassphrase,
  needsPassword,
  secretInput,
  onSecretChange,
  onReconnect,
  onCloseSession,
}: FileAuthOverlayProps) {
  return (
    <div className="absolute inset-0 z-20 flex items-center justify-center bg-black/55 backdrop-blur-[1px] p-4">
      <div
        className="animate-modal-in w-full max-w-md rounded-xl bg-[var(--bg-elevated)] border border-[var(--border-strong)] p-5 flex flex-col gap-3 text-xs"
        style={{ boxShadow: "var(--shadow-popover)" }}
      >
        <div className="flex items-center gap-2 font-semibold text-sm text-[var(--text-primary)]">
          <Lock className="w-4 h-4 text-[var(--accent-hover)]" />
          {status === "connecting"
            ? "Connexion en cours…"
            : "Session de transfert interrompue"}
        </div>
        {statusDetail && (
          <p className="text-[var(--text-secondary)] leading-relaxed break-words">
            {statusDetail}
          </p>
        )}
        {(needsPassphrase || needsPassword || status === "error") && (
          <div className="flex items-center gap-2">
            <KeyRound className="w-4 h-4 text-amber-400 shrink-0" />
            <input
              type="password"
              value={secretInput}
              onChange={(e) => onSecretChange(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  onReconnect();
                }
              }}
              placeholder={
                needsPassphrase
                  ? "Phrase secrète de la clé SSH (optionnel)…"
                  : "Mot de passe à la volée (optionnel)…"
              }
              className="flex-1 h-8 px-2.5 rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] text-xs text-[var(--text-primary)] focus:border-[var(--accent)] focus:outline-none"
            />
          </div>
        )}
        {status !== "connecting" && (
          <div className="flex justify-end gap-2">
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
        )}
      </div>
    </div>
  );
}
