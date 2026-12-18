import type { ReactNode } from "react";
import type { Protocol } from "../../types/models";
import { getProtocolMeta } from "../../lib/protocols";

export function ProtocolBadge({
  protocol,
  compact = false,
}: {
  protocol: Protocol;
  compact?: boolean;
}) {
  const meta = getProtocolMeta(protocol);
  return (
    <span
      className="font-mono-code inline-flex items-center justify-center rounded-md font-semibold tracking-tight shrink-0 border"
      style={{
        color: meta.accent,
        backgroundColor: meta.softBg,
        borderColor: `${meta.accent}33`,
        boxShadow: `0 0 12px ${meta.accent}1f`,
        fontSize: compact ? "9px" : "10px",
        padding: compact ? "1px 4.5px" : "2px 6.5px",
        lineHeight: 1.2,
      }}
    >
      {meta.badge}
    </span>
  );
}

export function PillBadge({
  children,
  tone = "neutral",
}: {
  children: ReactNode;
  tone?: "neutral" | "indigo" | "amber" | "emerald" | "rose";
}) {
  const tones: Record<string, string> = {
    neutral:
      "bg-[var(--glass-surface-bg)] text-[var(--text-secondary)] border-[var(--border-subtle)] shadow-[inset_0_1px_0_var(--glass-highlight)]",
    indigo: "bg-indigo-500/15 text-indigo-400 border-indigo-500/30",
    amber: "bg-amber-500/15 text-amber-400 border-amber-500/30",
    emerald: "bg-emerald-500/15 text-emerald-400 border-emerald-500/30",
    rose: "bg-rose-500/15 text-rose-400 border-rose-500/30",
  };

  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-[10px] font-medium whitespace-nowrap shrink-0 ${tones[tone]}`}
    >
      {children}
    </span>
  );
}
