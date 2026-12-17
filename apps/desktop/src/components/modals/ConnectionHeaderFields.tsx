import { Lock, Users } from "lucide-react";
import { PROTOCOLS } from "../../lib/protocols";
import type { Protocol, VaultSummary } from "../../types/models";

interface ConnectionHeaderFieldsProps {
  writableVaults: VaultSummary[];
  targetVaultId: string;
  isPersonalTarget: boolean;
  protocol: Protocol;
  onTargetVaultChange: (id: string) => void;
  onSelectProtocol: (p: Protocol) => void;
}

export function ConnectionHeaderFields({
  writableVaults,
  targetVaultId,
  isPersonalTarget,
  protocol,
  onTargetVaultChange,
  onSelectProtocol,
}: ConnectionHeaderFieldsProps) {
  return (
    <>
      {writableVaults.length > 1 && (
        <div className="rounded-lg border border-[var(--border-strong)] bg-[var(--bg-input)] p-2.5 flex flex-col gap-2">
          <div className="flex items-center justify-between gap-2 flex-wrap">
            <span className="text-xs font-medium text-[var(--text-secondary)]">
              Coffre cible
            </span>
            <div className="inline-flex rounded-md bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-0.5 gap-0.5 flex-wrap">
              {writableVaults.map((v) => {
                const active = v.id === targetVaultId;
                const Icon = v.kind === "shared" ? Users : Lock;
                return (
                  <button
                    key={v.id}
                    type="button"
                    onClick={() => onTargetVaultChange(v.id)}
                    className={`motion-fast inline-flex items-center gap-1.5 px-2.5 py-1 rounded text-xs font-medium cursor-pointer ${
                      active
                        ? v.kind === "personal"
                          ? "bg-indigo-500/20 text-indigo-300 border border-indigo-500/40"
                          : "bg-[var(--accent)] text-white"
                        : "text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                    }`}
                  >
                    <Icon className="w-3.5 h-3.5" />
                    {v.name}
                  </button>
                );
              })}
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
