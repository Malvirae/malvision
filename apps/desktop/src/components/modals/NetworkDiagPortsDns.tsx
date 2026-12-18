import { Copy, Globe, Play } from "lucide-react";
import type { DnsResult, PortCheckResult } from "../../types/models";
import { PillBadge } from "../ui/Badge";
import { Button } from "../ui/Button";

export function PortsTabContent({
  scanning,
  ports,
  customPort,
  error,
  onCustomPortChange,
  onScan,
}: {
  scanning: boolean;
  ports: PortCheckResult[];
  customPort: string;
  error: string | null;
  onCustomPortChange: (v: string) => void;
  onScan: () => void;
}) {
  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-end gap-2 flex-wrap">
        <label className="flex flex-col gap-1 text-xs w-40">
          <span className="text-[var(--text-secondary)] font-medium">Port custom (optionnel)</span>
          <input
            type="number"
            min={1}
            max={65535}
            value={customPort}
            onChange={(e) => onCustomPortChange(e.target.value)}
            placeholder="ex: 8080"
            className="h-8 px-2.5 rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] text-xs font-mono-code text-[var(--text-primary)]"
          />
        </label>
        <Button
          size="sm"
          variant="primary"
          disabled={scanning}
          icon={<Play className="w-3.5 h-3.5" />}
          onClick={onScan}
        >
          {scanning ? "Scan en cours…" : "Scanner les ports TCP"}
        </Button>
      </div>

      {error && (
        <div className="rounded-lg bg-rose-500/10 border border-rose-500/30 p-2.5 text-xs text-rose-300">
          {error}
        </div>
      )}

      <div className="rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-input)] overflow-hidden">
        {ports.length === 0 ? (
          <div className="p-6 text-center text-xs text-[var(--text-muted)]">
            {scanning
              ? "Test parallèle du port cible et des ports d'administration…"
              : "Scanne le port configuré + 21, 22, 80, 443, 3389, 5900, 8006, 8443."}
          </div>
        ) : (
          <div className="divide-y divide-[var(--border-subtle)] max-h-60 overflow-y-auto">
            {ports.map((p) => (
              <div
                key={p.port}
                className="flex items-center justify-between gap-3 px-3 py-2 text-xs"
              >
                <div className="flex items-center gap-2.5 min-w-0">
                  <span className="font-mono-code font-semibold text-[var(--text-primary)] w-14">
                    {p.port}
                  </span>
                  <span className="text-[var(--text-secondary)] truncate">{p.label}</span>
                </div>
                <PillBadge tone={p.open ? "emerald" : "neutral"}>
                  {p.open
                    ? `OUVERT${p.latency_ms !== null ? ` (${p.latency_ms} ms)` : ""}`
                    : "FERMÉ"}
                </PillBadge>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

export function DnsTabContent({
  loading,
  result,
  error,
  onResolve,
  onCopyAddress,
}: {
  loading: boolean;
  result: DnsResult | null;
  error: string | null;
  onResolve: () => void;
  onCopyAddress: (addr: string) => void;
}) {
  return (
    <div className="flex flex-col gap-3">
      <div>
        <Button
          size="sm"
          variant="primary"
          disabled={loading}
          icon={<Globe className="w-3.5 h-3.5" />}
          onClick={onResolve}
        >
          {loading ? "Résolution DNS…" : "Résoudre l'hôte"}
        </Button>
      </div>

      {error && (
        <div className="rounded-lg bg-rose-500/10 border border-rose-500/30 p-2.5 text-xs text-rose-300">
          {error}
        </div>
      )}

      <div className="rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-input)] p-3 flex flex-col gap-2">
        {!result ? (
          <div className="py-4 text-center text-xs text-[var(--text-muted)]">
            Cliquez sur Résoudre l&apos;hôte pour afficher les adresses IPv4/IPv6.
          </div>
        ) : (
          <>
            <div className="flex items-center justify-between text-[11px] text-[var(--text-secondary)]">
              <span>
                Hôte résolu : <strong className="font-mono-code text-[var(--text-primary)]">{result.host}</strong>
              </span>
              <span className="font-mono-code text-emerald-400">{result.latency_ms} ms</span>
            </div>
            <div className="flex flex-col gap-1.5 mt-1">
              {result.addresses.map((addr) => (
                <div
                  key={addr}
                  className="flex items-center justify-between rounded-md bg-[var(--bg-surface)] border border-[var(--border-subtle)] px-3 py-1.5"
                >
                  <span className="font-mono-code text-xs text-[var(--text-primary)] allow-select">
                    {addr}
                  </span>
                  <button
                    type="button"
                    onClick={() => onCopyAddress(addr)}
                    title="Copier l'adresse IP"
                    className="p-1 rounded text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
                  >
                    <Copy className="w-3.5 h-3.5" />
                  </button>
                </div>
              ))}
            </div>
          </>
        )}
      </div>
    </div>
  );
}
