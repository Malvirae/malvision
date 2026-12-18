import { Play, Square } from "lucide-react";
import type { PingReply, TracerouteHop } from "../../types/models";
import { Button } from "../ui/Button";

export function PingTabContent({
  running,
  replies,
  error,
  onStart,
  onStop,
}: {
  running: boolean;
  replies: PingReply[];
  error: string | null;
  onStart: (count: number) => void;
  onStop: () => void;
}) {
  const received = replies.filter((r) => r.success);
  const rtts = received
    .map((r) => r.rtt_ms)
    .filter((v): v is number => v !== null);
  const lossPct =
    replies.length > 0
      ? Math.round(((replies.length - received.length) / replies.length) * 100)
      : 0;
  const minRtt = rtts.length > 0 ? Math.min(...rtts) : null;
  const maxRtt = rtts.length > 0 ? Math.max(...rtts) : null;
  const avgRtt =
    rtts.length > 0 ? Math.round(rtts.reduce((acc, n) => acc + n, 0) / rtts.length) : null;

  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-center justify-between gap-2 flex-wrap">
        <div className="flex items-center gap-2">
          <Button
            size="sm"
            variant="primary"
            disabled={running}
            icon={<Play className="w-3.5 h-3.5" />}
            onClick={() => onStart(4)}
          >
            Ping x4
          </Button>
          <Button
            size="sm"
            variant="secondary"
            disabled={running}
            icon={<Play className="w-3.5 h-3.5" />}
            onClick={() => onStart(10)}
          >
            Ping x10
          </Button>
          {running && (
            <Button
              size="sm"
              variant="danger"
              icon={<Square className="w-3.5 h-3.5" />}
              onClick={onStop}
            >
              Stop
            </Button>
          )}
        </div>

        {replies.length > 0 && (
          <div className="font-mono-code text-[11px] text-[var(--text-secondary)] flex items-center gap-3">
            <span>
              Perte : <strong className={lossPct > 0 ? "text-rose-400" : "text-emerald-400"}>{lossPct}%</strong>
            </span>
            {minRtt !== null && avgRtt !== null && maxRtt !== null && (
              <span>
                Min/Moy/Max : <strong className="text-[var(--text-primary)]">{minRtt}/{avgRtt}/{maxRtt} ms</strong>
              </span>
            )}
          </div>
        )}
      </div>

      {error && (
        <div className="rounded-lg bg-rose-500/10 border border-rose-500/30 p-2.5 text-xs text-rose-300">
          {error}
        </div>
      )}

      <div className="rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-input)] overflow-hidden">
        <div className="grid grid-cols-12 px-3 py-1.5 text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)] border-b border-[var(--border-subtle)]">
          <div className="col-span-2">#</div>
          <div className="col-span-4">IP répondante</div>
          <div className="col-span-2">RTT</div>
          <div className="col-span-2">TTL</div>
          <div className="col-span-2 text-right">État</div>
        </div>
        {replies.length === 0 ? (
          <div className="p-6 text-center text-xs text-[var(--text-muted)]">
            {running ? "Envoi des paquets ICMP Windows…" : "Cliquez sur Ping x4 ou x10 pour démarrer."}
          </div>
        ) : (
          <div className="divide-y divide-[var(--border-subtle)] max-h-60 overflow-y-auto">
            {replies.map((r) => (
              <div key={r.seq} className="grid grid-cols-12 px-3 py-1.5 text-xs font-mono-code">
                <div className="col-span-2 text-[var(--text-muted)]">#{r.seq}</div>
                <div className="col-span-4 text-[var(--text-primary)] truncate">{r.addr ?? "—"}</div>
                <div className="col-span-2 text-[var(--text-secondary)]">
                  {r.rtt_ms !== null ? `${r.rtt_ms} ms` : "—"}
                </div>
                <div className="col-span-2 text-[var(--text-secondary)]">{r.ttl ?? "—"}</div>
                <div className={`col-span-2 text-right ${r.success ? "text-emerald-400" : "text-rose-400"}`}>
                  {r.success ? "OK" : r.error ?? "Échec"}
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

export function TracerouteTabContent({
  running,
  hops,
  error,
  onStart,
  onStop,
}: {
  running: boolean;
  hops: TracerouteHop[];
  error: string | null;
  onStart: () => void;
  onStop: () => void;
}) {
  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-center gap-2">
        <Button
          size="sm"
          variant="primary"
          disabled={running}
          icon={<Play className="w-3.5 h-3.5" />}
          onClick={onStart}
        >
          Lancer Traceroute (max 24 sauts)
        </Button>
        {running && (
          <Button
            size="sm"
            variant="danger"
            icon={<Square className="w-3.5 h-3.5" />}
            onClick={onStop}
          >
            Stop
          </Button>
        )}
      </div>

      {error && (
        <div className="rounded-lg bg-rose-500/10 border border-rose-500/30 p-2.5 text-xs text-rose-300">
          {error}
        </div>
      )}

      <div className="rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-input)] overflow-hidden">
        <div className="grid grid-cols-12 px-3 py-1.5 text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)] border-b border-[var(--border-subtle)]">
          <div className="col-span-2">Saut</div>
          <div className="col-span-5">Adresse IP</div>
          <div className="col-span-2">RTT</div>
          <div className="col-span-3 text-right">Statut</div>
        </div>
        {hops.length === 0 ? (
          <div className="p-6 text-center text-xs text-[var(--text-muted)]">
            {running ? "Découverte du chemin en cours…" : "Lancez un traceroute ICMP natif sans fenêtre console."}
          </div>
        ) : (
          <div className="divide-y divide-[var(--border-subtle)] max-h-60 overflow-y-auto">
            {hops.map((h) => (
              <div key={h.hop} className="grid grid-cols-12 px-3 py-1.5 text-xs font-mono-code">
                <div className="col-span-2 text-[var(--text-muted)]">{h.hop}</div>
                <div className="col-span-5 text-[var(--text-primary)] truncate">
                  {h.addr ?? "* * *"}
                </div>
                <div className="col-span-2 text-[var(--text-secondary)]">
                  {h.rtt_ms !== null ? `${h.rtt_ms} ms` : "—"}
                </div>
                <div
                  className={`col-span-3 text-right ${
                    h.reached_target
                      ? "text-emerald-400"
                      : h.timed_out
                        ? "text-amber-400"
                        : "text-[var(--text-secondary)]"
                  }`}
                >
                  {h.reached_target ? "Cible atteinte" : h.timed_out ? "Timeout" : "Relais"}
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
