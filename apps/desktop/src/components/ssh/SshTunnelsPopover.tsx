import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Network } from "lucide-react";
import type { TunnelStatusInfo } from "../../types/models";
import { Button } from "../ui/Button";

interface SshTunnelsPopoverProps {
  tunnels: TunnelStatusInfo[];
}

export function SshTunnelsPopover({ tunnels }: SshTunnelsPopoverProps) {
  const [open, setOpen] = useState(false);
  const triggerRef = useRef<HTMLDivElement>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{ top: number; left: number }>({ top: 0, left: 0 });

  const updatePos = useCallback(() => {
    const trig = triggerRef.current;
    const panel = panelRef.current;
    if (!trig) return;
    const r = trig.getBoundingClientRect();
    const w = panel?.getBoundingClientRect().width || 320;
    setPos({
      top: Math.min(r.bottom + 8, window.innerHeight - 180),
      left: Math.max(8, Math.min(r.right - w, window.innerWidth - w - 8)),
    });
  }, []);

  useLayoutEffect(() => {
    if (open) updatePos();
  }, [open, updatePos]);

  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      const target = e.target as Node;
      if (triggerRef.current?.contains(target) || panelRef.current?.contains(target)) return;
      setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpen(false);
    };
    window.addEventListener("mousedown", onDown);
    window.addEventListener("keydown", onKey);
    window.addEventListener("resize", updatePos);
    return () => {
      window.removeEventListener("mousedown", onDown);
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("resize", updatePos);
    };
  }, [open, updatePos]);

  if (tunnels.length === 0) return null;

  const activeCount = tunnels.filter((t) => t.active && !t.error).length;

  return (
    <div ref={triggerRef} className="inline-flex">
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

      {open &&
        createPortal(
          <div
            ref={panelRef}
            className="lg-menu glass-modal-in z-[9999] w-80 rounded-2xl p-3 flex flex-col gap-2 text-xs backdrop-blur-2xl"
            style={{ position: "fixed", top: pos.top, left: pos.left }}
          >
            <div className="text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
              Redirections de ports actives
            </div>
            {tunnels.map((t) => (
              <div
                key={t.id}
                className="rounded-xl bg-[var(--bg-input)] border border-[var(--border-subtle)] px-2.5 py-2 flex flex-col gap-1"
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
          </div>,
          document.body,
        )}
    </div>
  );
}
