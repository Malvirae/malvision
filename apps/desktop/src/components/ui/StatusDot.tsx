import type { HostProbeResult } from "../../types/models";

interface StatusDotProps {
  probe?: HostProbeResult;
  showLatency?: boolean;
  size?: "sm" | "md";
}

function formatCheckedTime(iso: string): string {
  try {
    return new Date(iso).toLocaleTimeString([], {
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
    });
  } catch {
    return "";
  }
}

export function StatusDot({ probe, showLatency = false, size = "sm" }: StatusDotProps) {
  if (!probe || probe.state === "not_applicable") {
    return null;
  }

  const dim = size === "md" ? "w-2 h-2" : "w-1.5 h-1.5";
  const timeStr = formatCheckedTime(probe.checked_at);
  const timeSuffix = timeStr ? ` (vérifié à ${timeStr})` : "";

  if (probe.state === "checking") {
    return (
      <span
        title="Vérification du statut en cours…"
        className={`inline-block ${dim} rounded-full bg-amber-400 shadow-[0_0_6px_rgba(251,191,36,0.55)] shrink-0`}
      />
    );
  }

  if (probe.state === "online") {
    const msText = probe.latency_ms !== null ? `${probe.latency_ms} ms` : "OK";
    return (
      <span className="inline-flex items-center gap-1 shrink-0" title={`En ligne · ${msText}${timeSuffix}`}>
        <span
          className={`inline-block ${dim} rounded-full bg-emerald-400 shadow-[0_0_6px_rgba(52,211,153,0.65)]`}
        />
        {showLatency && probe.latency_ms !== null && (
          <span className="font-mono-code text-[10px] text-emerald-400 tabular-nums">
            {probe.latency_ms} ms
          </span>
        )}
      </span>
    );
  }

  return (
    <span
      className="inline-flex items-center gap-1 shrink-0"
      title={`Hors ligne · ${probe.detail ?? "Injoignable"}${timeSuffix}`}
    >
      <span className={`inline-block ${dim} rounded-full bg-rose-400/90`} />
      {showLatency && (
        <span className="font-mono-code text-[10px] text-rose-400">Hors ligne</span>
      )}
    </span>
  );
}
