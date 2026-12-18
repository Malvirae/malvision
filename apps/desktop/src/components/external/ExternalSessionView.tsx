import { useCallback, useEffect, useRef, useState } from "react";
import { Copy, ExternalLink, KeyRound, Play, Settings, ShieldCheck } from "lucide-react";
import { api } from "../../lib/api";
import type { ExternalLaunchResult, MergedConnection, SessionTab } from "../../types/models";
import { PillBadge } from "../ui/Badge";
import { Button } from "../ui/Button";

interface ExternalSessionViewProps {
  session: SessionTab;
  connection: MergedConnection | null;
  clipboardClearSecs: number;
  onCopyPassword: (connId: string) => void;
  onOpenSettings?: () => void;
  onNotify?: (title: string, tone: "info" | "success" | "error", detail?: string) => void;
}

export function ExternalSessionView({
  session,
  connection,
  clipboardClearSecs,
  onCopyPassword,
  onOpenSettings,
  onNotify,
}: ExternalSessionViewProps) {
  const onNotifyRef = useRef(onNotify);
  onNotifyRef.current = onNotify;
  const autoLaunchedForRef = useRef<string | null>(null);
  const launchingRef = useRef(false);

  const [result, setResult] = useState<ExternalLaunchResult | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const isAnyDesk = session.protocol === "anydesk";
  const appLabel = isAnyDesk ? "AnyDesk" : "RustDesk";
  const remoteId =
    connection?.connection.protocol_config.type === "external_app"
      ? connection.connection.protocol_config.remote_id
      : session.host;

  const launchNow = useCallback(async () => {
    if (launchingRef.current) return;
    launchingRef.current = true;
    setBusy(true);
    setErrorMsg(null);
    try {
      const res = await api.externalLaunch(session.session_id);
      setResult(res);
      if (res.password_mode === "clipboard_recommended" && res.clipboard_clear_secs) {
        onNotifyRef.current?.(
          `${appLabel} lancé (PID ${res.pid})`,
          "success",
          `Mot de passe copié (${res.clipboard_clear_secs} s) pour collage rapide sans exposition CLI.`,
        );
      } else {
        onNotifyRef.current?.(`${appLabel} lancé`, "success", `PID ${res.pid}`);
      }
    } catch (err) {
      const msg = String(err);
      setErrorMsg(msg);
      onNotifyRef.current?.(`Échec lancement ${appLabel}`, "error", msg);
    } finally {
      setBusy(false);
      launchingRef.current = false;
    }
  }, [appLabel, session.session_id]);

  useEffect(() => {
    if (autoLaunchedForRef.current !== session.session_id) {
      autoLaunchedForRef.current = session.session_id;
      void launchNow();
    }
  }, [launchNow, session.session_id]);

  const modeLabel =
    result?.password_mode === "stdin_pipe"
      ? "Injection pipe stdin sécurisé (zeroize)"
      : result?.password_mode === "clipboard_recommended"
        ? `Mode sécurisé sans CLI (presse-papiers ${result.clipboard_clear_secs ?? clipboardClearSecs}s)`
        : result?.password_mode === "cli_opt_in"
          ? "Injection CLI --password (opt-in)"
          : "Sans mot de passe";

  return (
    <div className="flex-1 min-w-0 min-h-0 flex items-center justify-center p-6 bg-[var(--bg-app)]">
      <div className="w-full max-w-xl rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-6 flex flex-col gap-5">
        <div className="flex items-start justify-between gap-3">
          <div className="flex items-center gap-3 min-w-0">
            <div className="w-10 h-10 rounded-lg bg-[var(--accent-soft)] border border-[var(--accent-ring)] flex items-center justify-center shrink-0">
              <ExternalLink className="w-5 h-5 text-[var(--accent-hover)]" />
            </div>
            <div className="min-w-0">
              <div className="text-sm font-semibold text-[var(--text-primary)] truncate">
                {session.title} — Client {appLabel}
              </div>
              <div className="font-mono-code text-xs text-[var(--text-muted)] truncate allow-select">
                ID distant : {remoteId}
              </div>
            </div>
          </div>
          <PillBadge tone={errorMsg ? "rose" : result ? "emerald" : "indigo"}>
            {errorMsg ? "Binaire / Lancement requis" : result ? `PID ${result.pid}` : "Lancement…"}
          </PillBadge>
        </div>

        {result && (
          <div className="rounded-lg bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3 flex flex-col gap-2 text-xs">
            <div className="flex items-center gap-2 text-emerald-400 font-medium">
              <ShieldCheck className="w-4 h-4 shrink-0" />
              <span>{modeLabel}</span>
            </div>
            <div className="font-mono-code text-[11px] text-[var(--text-muted)] break-all allow-select">
              {result.executable_path}
            </div>
          </div>
        )}

        {errorMsg && (
          <div className="rounded-lg bg-rose-500/10 border border-rose-500/30 p-3 text-xs text-rose-300 flex flex-col gap-2">
            <span>{errorMsg}</span>
            {onOpenSettings && (
              <div>
                <Button
                  size="xs"
                  variant="secondary"
                  icon={<Settings className="w-3 h-3" />}
                  onClick={onOpenSettings}
                >
                  Configurer dans Paramètres → Protocoles
                </Button>
              </div>
            )}
          </div>
        )}

        <div className="flex flex-wrap items-center gap-2">
          <Button
            size="md"
            variant="primary"
            disabled={busy}
            icon={<Play className="w-4 h-4" />}
            onClick={() => void launchNow()}
          >
            {busy ? "Lancement…" : `Relancer ${appLabel}`}
          </Button>
          <Button
            size="md"
            variant="secondary"
            icon={<KeyRound className="w-4 h-4" />}
            onClick={() => onCopyPassword(session.connection_id)}
          >
            Copier le mot de passe ({clipboardClearSecs}s)
          </Button>
          <Button
            size="md"
            variant="ghost"
            icon={<Copy className="w-4 h-4" />}
            onClick={() => {
              void navigator.clipboard.writeText(remoteId);
              onNotifyRef.current?.("ID distant copié", "info", remoteId);
            }}
          >
            Copier l'ID distant
          </Button>
        </div>
      </div>
    </div>
  );
}
