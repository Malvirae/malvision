import { ShieldAlert, ShieldCheck, XOctagon } from "lucide-react";
import type { HostKeyPromptInfo } from "../../types/models";
import { Button } from "../ui/Button";

interface SshHostKeyOverlayProps {
  prompt: HostKeyPromptInfo;
  onDecision: (accept: boolean, remember: boolean) => void;
}

export function SshHostKeyOverlay({ prompt, onDecision }: SshHostKeyOverlayProps) {
  const isMismatch = prompt.kind === "mismatch";

  return (
    <div className="absolute inset-0 z-30 flex items-center justify-center bg-black/65 backdrop-blur-[2px] p-4">
      <div
        className={`animate-modal-in w-full max-w-lg rounded-xl border p-5 flex flex-col gap-4 bg-[var(--bg-elevated)] ${
          isMismatch ? "border-rose-500/60" : "border-[var(--accent-ring)]"
        }`}
        style={{ boxShadow: "var(--shadow-popover)" }}
      >
        <div className="flex items-start gap-3">
          <div
            className={`w-10 h-10 rounded-lg flex items-center justify-center shrink-0 border ${
              isMismatch
                ? "bg-rose-500/15 border-rose-500/40 text-rose-400"
                : "bg-[var(--accent-soft)] border-[var(--accent-ring)] text-[var(--accent-hover)]"
            }`}
          >
            {isMismatch ? <ShieldAlert className="w-5 h-5" /> : <ShieldCheck className="w-5 h-5" />}
          </div>
          <div className="min-w-0">
            <h3 className="text-sm font-semibold text-[var(--text-primary)]">
              {isMismatch
                ? "Alerte de sécurité : la clé d'hôte a changé !"
                : "Nouvelle clé d'hôte SSH (TOFU)"}
            </h3>
            <p className="text-xs text-[var(--text-secondary)] mt-1 leading-relaxed">
              {isMismatch ? (
                <>
                  L'empreinte présentée par{" "}
                  <span className="font-mono-code text-[var(--text-primary)]">
                    {prompt.host}:{prompt.port}
                  </span>{" "}
                  ne correspond pas à celle enregistrée. Cela peut indiquer une réinstallation
                  du serveur ou une attaque <strong className="text-rose-400">Man-in-the-Middle</strong>.
                </>
              ) : (
                <>
                  L'authenticité de l'hôte{" "}
                  <span className="font-mono-code text-[var(--text-primary)]">
                    {prompt.host}:{prompt.port}
                  </span>{" "}
                  n'a pas encore été vérifiée. Souhaitez-vous approuver cette clé ?
                </>
              )}
            </p>
          </div>
        </div>

        <div className="rounded-lg bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3 flex flex-col gap-2 text-xs">
          <div className="flex items-center justify-between gap-2">
            <span className="text-[var(--text-muted)] shrink-0">Algorithme</span>
            <span className="font-mono-code text-[var(--text-primary)] truncate">
              {prompt.algorithm}
            </span>
          </div>
          {isMismatch && prompt.expected_fingerprint && (
            <div className="flex flex-col gap-0.5">
              <span className="text-[10px] uppercase tracking-wider text-[var(--text-muted)]">
                Empreinte attendue (mémorisée)
              </span>
              <code className="font-mono-code text-[11px] text-amber-400 break-all allow-select">
                {prompt.expected_fingerprint}
              </code>
            </div>
          )}
          <div className="flex flex-col gap-0.5">
            <span className="text-[10px] uppercase tracking-wider text-[var(--text-muted)]">
              {isMismatch ? "Nouvelle empreinte reçue" : "Empreinte SHA-256"}
            </span>
            <code
              className={`font-mono-code text-[11px] break-all allow-select ${
                isMismatch ? "text-rose-400" : "text-[var(--text-primary)]"
              }`}
            >
              {prompt.fingerprint_sha256}
            </code>
          </div>
        </div>

        <div className="flex items-center justify-end gap-2 flex-wrap">
          <Button
            variant="danger"
            size="sm"
            icon={<XOctagon className="w-3.5 h-3.5" />}
            onClick={() => onDecision(false, false)}
          >
            Refuser
          </Button>
          <Button
            variant="secondary"
            size="sm"
            onClick={() => onDecision(true, false)}
          >
            Accepter une seule fois
          </Button>
          <Button
            variant="primary"
            size="sm"
            onClick={() => onDecision(true, true)}
          >
            {isMismatch ? "Remplacer et mémoriser" : "Accepter et mémoriser"}
          </Button>
        </div>
      </div>
    </div>
  );
}
