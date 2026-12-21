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
      className={`font-mono-code inline-flex items-center justify-center rounded-lg font-semibold tracking-tight leading-none whitespace-nowrap shrink-0 border ${
        compact ? "h-[18px] px-1.5 text-[9.5px]" : "h-[20px] px-2 text-[10px]"
      }`}
      style={{
        color: meta.accent,
        backgroundColor: meta.softBg,
        borderColor: `${meta.accent}42`,
        boxShadow: `inset 0 1px 0 rgba(255,255,255,0.20), 0 0 14px ${meta.accent}24`,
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
      "bg-[var(--lg-pill-bg)] text-[var(--text-secondary)] border-[var(--border-subtle)] shadow-[inset_0_1px_0_var(--glass-highlight)]",
    indigo: "bg-indigo-500/18 text-indigo-400 border-indigo-400/35",
    amber: "bg-amber-500/18 text-amber-400 border-amber-400/35",
    emerald: "bg-emerald-500/18 text-emerald-400 border-emerald-400/35",
    rose: "bg-rose-500/18 text-rose-400 border-rose-400/35",
  };

  return (
    <span
      className={`inline-flex items-center justify-center gap-1 h-[20px] rounded-full border px-2.5 text-[10px] leading-none font-medium whitespace-nowrap shrink-0 ${tones[tone]}`}
    >
      {children}
    </span>
  );
}
