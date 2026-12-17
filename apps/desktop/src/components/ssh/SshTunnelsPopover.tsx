import { useEffect, useRef, useState } from "react";
import { Network } from "lucide-react";
import type { TunnelStatusInfo } from "../../types/models";
import { Button } from "../ui/Button";

interface SshTunnelsPopoverProps {
  tunnels: TunnelStatusInfo[];
}

export function SshTunnelsPopover({ tunnels }: SshTunnelsPopoverProps) {
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) setOpen(false);
    };
    window.addEventListener("mousedown", onDown);
    return () => window.removeEventListener("mousedown", onDown);
  }, [open]);

  if (tunnels.length === 0) return null;

  const activeCount = tunnels.filter((t) => t.active && !t.error).length;

  return (
    <div ref={ref} className="relative">
      <Button
        size="xs"
        variant={open ? "secondary" : "ghost"}
        icon={
          <Network
            className={`w-3 h-3 shrink-0 ${
              activeCount === tunnels.length ? "text-emerald-400" : "text-amber-400"
            }`}
          />
        }
        onClick={() => setOpen((v) => !v)}
        title="Statut des redirections de ports SSH (-L / -R)"
      >
        Tunnels ({activeCount}/{tunnels.length})
      </Button>

      {open && (
        <div
          className="animate-modal-in absolute right-0 top-8 z-40 w-80 rounded-lg bg-[var(--bg-elevated)] border border-[var(--border-strong)] p-3 flex flex-col gap-2 text-xs"
          style={{ boxShadow: "var(--shadow-popover)" }}
        >
          <div className="text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
            Redirections de ports actives
          </div>
          {tunnels.map((t) => (
            <div
              key={t.id}
              className="rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] px-2.5 py-2 flex flex-col gap-1"
            >
              <div className="flex items-center justify-between gap-2">
                <span className="font-mono-code text-[11px] text-[var(--text-primary)] truncate">
                  {t.spec}
                </span>
                <span
                  className={`w-2 h-2 rounded-full shrink-0 ${
                    t.active && !t.error
                      ? "bg-emerald-400"
                      : t.error
                        ? "bg-rose-400"
                        : "bg-zinc-500"
                  }`}
                />
              </div>
              {t.bound_port !== null && (
                <div className="text-[10px] text-[var(--text-muted)] font-mono-code">
                  Port lié : {t.bound_port}
                </div>
              )}
              {t.error && (
                <div className="text-[10px] text-rose-400 break-words">{t.error}</div>
              )}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
