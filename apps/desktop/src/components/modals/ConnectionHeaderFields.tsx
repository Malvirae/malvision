import { Lock, Users } from "lucide-react";
import { PROTOCOLS } from "../../lib/protocols";
import type { Protocol, VaultSummary } from "../../types/models";

interface ConnectionHeaderFieldsProps {
  editing: boolean;
  sharedVault?: VaultSummary;
  personalVaultId: string;
  targetVaultId: string;
  isPersonalTarget: boolean;
  protocol: Protocol;
  onTargetVaultChange: (id: string) => void;
  onSelectProtocol: (p: Protocol) => void;
}

export function ConnectionHeaderFields({
  editing,
  sharedVault,
  personalVaultId,
  targetVaultId: _targetVaultId,
  isPersonalTarget,
  protocol,
  onTargetVaultChange,
  onSelectProtocol,
}: ConnectionHeaderFieldsProps) {
  return (
    <>
      {!editing && sharedVault && (
        <div className="rounded-lg border border-[var(--border-strong)] bg-[var(--bg-input)] p-2.5 flex flex-col gap-2">
          <div className="flex items-center justify-between gap-2">
            <span className="text-xs font-medium text-[var(--text-secondary)]">
              Portée de stockage
            </span>
            <div className="inline-flex rounded-md bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-0.5 gap-0.5">
              <button
                type="button"
                onClick={() => onTargetVaultChange(sharedVault.id)}
                className={`motion-fast inline-flex items-center gap-1.5 px-2.5 py-1 rounded text-xs font-medium cursor-pointer ${
                  !isPersonalTarget
                    ? "bg-[var(--accent)] text-white"
                    : "text-[var(--text-secondary)]"
                }`}
              >
                <Users className="w-3.5 h-3.5" />
                Partagé ({sharedVault.name})
              </button>
              <button
                type="button"
                onClick={() => onTargetVaultChange(personalVaultId)}
                className={`motion-fast inline-flex items-center gap-1.5 px-2.5 py-1 rounded text-xs font-medium cursor-pointer ${
                  isPersonalTarget
                    ? "bg-indigo-500/20 text-indigo-300 border border-indigo-500/40"
                    : "text-[var(--text-secondary)]"
                }`}
              >
                <Lock className="w-3.5 h-3.5" />
                Perso
              </button>
            </div>
          </div>
          {isPersonalTarget && (
            <p className="text-[11px] text-indigo-300/90">
              Enregistré uniquement dans votre coffre personnel — invisible pour l'équipe (même dans un dossier partagé).
            </p>
          )}
        </div>
      )}

      <div>
        <span className="text-xs font-medium text-[var(--text-secondary)] block mb-1.5">
          Protocole
        </span>
        <div className="grid grid-cols-4 sm:grid-cols-8 gap-1.5">
          {PROTOCOLS.map((p) => {
            const active = p.id === protocol;
            return (
              <button
                key={p.id}
                type="button"
                onClick={() => onSelectProtocol(p.id)}
                className={`motion-fast h-8 rounded-md text-[11px] font-semibold border cursor-pointer ${
                  active
                    ? "border-[var(--accent)] bg-[var(--accent-soft)] text-[var(--text-primary)]"
                    : "border-[var(--border-subtle)] bg-[var(--bg-input)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                }`}
                style={active ? { borderColor: p.accent, color: p.accent } : undefined}
              >
                {p.label}
              </button>
            );
          })}
        </div>
      </div>
    </>
  );
}
