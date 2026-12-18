import { Check, Loader2 } from "lucide-react";
import malvisionLogo from "../assets/malvision-logo.png";

interface ProgressViewProps {
  heading: string;
  percent: number;
  statusLabel: string;
  steps: string[];
  activeStepIndex: number;
}

export function ProgressView({
  heading,
  percent,
  statusLabel,
  steps,
  activeStepIndex,
}: ProgressViewProps) {
  const clamped = Math.max(0, Math.min(100, percent));

  return (
    <div className="panel-in flex-1 min-h-0 flex flex-col justify-center gap-5">
      <div className="flex items-center gap-3.5">
        <div className="lg-card h-12 w-12 rounded-2xl flex items-center justify-center shrink-0">
          <img src={malvisionLogo} alt="Malvision" className="w-7 h-7 object-contain" />
        </div>
        <div className="flex-1 min-w-0">
          <h1 className="text-[18px] font-semibold tracking-tight text-[var(--text-primary)]">
            {heading}
          </h1>
          <p className="text-xs text-[var(--text-secondary)] mt-0.5 truncate">{statusLabel}</p>
        </div>
        <span className="font-mono-code text-sm font-semibold text-[var(--accent-hover)] shrink-0">
          {clamped}%
        </span>
      </div>

      <div className="h-3 rounded-full bg-white/8 border border-white/12 overflow-hidden p-0.5">
        <div
          className="progress-sheen relative h-full rounded-full bg-gradient-to-r from-[#4F46E5] via-[#6366F1] to-[#22D3EE] transition-all duration-300 ease-out overflow-hidden shadow-[0_0_16px_rgba(99,102,241,0.55)]"
          style={{ width: `${Math.max(4, clamped)}%` }}
        />
      </div>

      <div className="lg-card rounded-2xl px-4 py-2.5 flex flex-col gap-2">
        {steps.map((label, idx) => {
          const done = idx < activeStepIndex || clamped >= 100;
          const active = idx === activeStepIndex && clamped < 100;
          return (
            <div key={label} className="flex items-center gap-2.5 text-xs">
              <span
                className={`w-5 h-5 rounded-full inline-flex items-center justify-center shrink-0 border transition-colors ${
                  done
                    ? "bg-emerald-500/20 border-emerald-400/50 text-emerald-300"
                    : active
                      ? "bg-[var(--accent-soft)] border-[var(--accent-ring)] text-[var(--accent-hover)]"
                      : "bg-white/5 border-white/10 text-[var(--text-muted)]"
                }`}
              >
                {done ? (
                  <Check className="w-3 h-3" />
                ) : active ? (
                  <Loader2 className="w-3 h-3 animate-spin" />
                ) : (
                  <span className="w-1.5 h-1.5 rounded-full bg-current opacity-50" />
                )}
              </span>
              <span
                className={
                  done
                    ? "text-[var(--text-primary)]"
                    : active
                      ? "text-[var(--text-primary)] font-medium"
                      : "text-[var(--text-muted)]"
                }
              >
                {label}
              </span>
            </div>
          );
        })}
      </div>
    </div>
  );
}
