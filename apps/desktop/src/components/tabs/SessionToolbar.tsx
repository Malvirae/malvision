import {
  Activity,
  Code2,
  Columns2,
  Copy,
  Eraser,
  ExternalLink,
  Keyboard,
  KeyRound,
  Lock,
  Maximize2,
  Monitor,
  Power,
  RefreshCw,
  Search,
  ShieldAlert,
  StickyNote,
  X,
} from "lucide-react";
import type {
  MergedConnection,
  SessionTab,
  TunnelStatusInfo,
} from "../../types/models";
import { SshTunnelsPopover } from "../ssh/SshTunnelsPopover";
import { PillBadge, ProtocolBadge } from "../ui/Badge";
import { Button } from "../ui/Button";

interface SessionToolbarProps {
  session: SessionTab;
  connection: MergedConnection | null;
  endpoint: string;
  isSsh: boolean;
  isFiles: boolean;
  isRdp: boolean;
  drawer: "none" | "notes" | "snippets";
  tunnels: TunnelStatusInfo[];
  clipboardClearSecs: number;
  isDetached: boolean;
  onToggleSnippets: () => void;
  onToggleSearch: () => void;
  onClearTerminal: () => void;
  onRefreshFiles: () => void;
  onToggleTransfers: () => void;
  onRdpAction: (
    action: "ctrl_alt_del" | "ctrl_alt_end" | "fullscreen" | "multimon_mstsc",
  ) => void;
  onCopyHost: (host: string) => void;
  onCopyPassword: (connId: string) => void;
  onSendWol: (item: MergedConnection) => void;
  onToggleNotes: () => void;
  onReconnect: () => void;
  onSplitHorizontal?: (sessionId: string) => void;
  onDetach?: (sessionId: string) => void;
  onClose: (sessionId: string) => void;
}

export function SessionToolbar({
  session,
  connection,
  endpoint,
  isSsh,
  isFiles,
  isRdp,
  drawer,
  tunnels,
  clipboardClearSecs,
  isDetached,
  onToggleSnippets,
  onToggleSearch,
  onClearTerminal,
  onRefreshFiles,
  onToggleTransfers,
  onRdpAction,
  onCopyHost,
  onCopyPassword,
  onSendWol,
  onToggleNotes,
  onReconnect,
  onSplitHorizontal,
  onDetach,
  onClose,
}: SessionToolbarProps) {
  const statusTone =
    session.status === "connected"
      ? "emerald"
      : session.status === "error"
        ? "neutral"
        : "amber";
  const statusLabel =
    session.status === "connected"
      ? isSsh || isFiles
        ? "Connecté"
        : "Prête"
      : session.status === "connecting"
        ? "Connexion…"
        : session.status === "error"
          ? "Erreur"
          : "Déconnecté";

  return (
    <div className="h-9 shrink-0 px-2.5 border-b border-[var(--border-subtle)] bg-[var(--bg-sidebar)] flex items-center justify-between gap-2 overflow-x-auto">
      <div className="flex items-center gap-2 min-w-0">
        <ProtocolBadge protocol={session.protocol} compact />
        <span className="text-xs font-semibold text-[var(--text-primary)] truncate">
          {session.title}
        </span>
        <span className="font-mono-code text-[11px] text-[var(--text-muted)] truncate allow-select">
          {endpoint}
        </span>
        <PillBadge tone={statusTone}>{statusLabel}</PillBadge>

        {isFiles && (
          <PillBadge tone={session.protocol === "ftp" ? "amber" : "emerald"}>
            <span className="inline-flex items-center gap-1 whitespace-nowrap shrink-0">
              {session.protocol === "ftp" ? (
                <ShieldAlert className="w-3 h-3 shrink-0" />
              ) : (
                <Lock className="w-3 h-3 shrink-0" />
              )}
              {session.protocol === "sftp"
                ? "SFTP Chiffré"
                : session.protocol === "ftps"
                  ? "FTPS TLS"
                  : "FTP non chiffré"}
            </span>
          </PillBadge>
        )}
      </div>

      <div className="flex items-center gap-1 shrink-0">
        {isSsh && (
          <>
            <Button
              size="xs"
              variant={drawer === "snippets" ? "secondary" : "ghost"}
              icon={<Code2 className="w-3 h-3 text-emerald-400 shrink-0" />}
              onClick={onToggleSnippets}
              title="Barre de Snippets SSH"
            >
              Snippets
            </Button>
            <SshTunnelsPopover tunnels={tunnels} />
            <Button
              size="xs"
              variant="ghost"
              icon={<Search className="w-3 h-3 shrink-0" />}
              onClick={onToggleSearch}
              title="Rechercher dans le terminal (Ctrl+Shift+F)"
            />
            <Button
              size="xs"
              variant="ghost"
              icon={<Eraser className="w-3 h-3 shrink-0" />}
              onClick={onClearTerminal}
              title="Effacer le terminal"
            />
          </>
        )}

        {isFiles && (
          <>
            <Button
              size="xs"
              variant="ghost"
              icon={<RefreshCw className="w-3 h-3 shrink-0" />}
              onClick={onRefreshFiles}
              title="Actualiser les deux volets"
            >
              Actualiser
            </Button>
            <Button
              size="xs"
              variant="ghost"
              icon={<Activity className="w-3 h-3 text-sky-400 shrink-0" />}
              onClick={onToggleTransfers}
              title="Transferts & Journal"
            >
              Transferts/Journal
            </Button>
          </>
        )}

        {isRdp && (
          <>
            <Button
              size="xs"
              variant="ghost"
              icon={<Keyboard className="w-3 h-3 text-sky-400 shrink-0" />}
              onClick={() => onRdpAction("ctrl_alt_del")}
              title="Envoyer Ctrl+Alt+Suppr"
            >
              Ctrl+Alt+Suppr
            </Button>
            <Button
              size="xs"
              variant="ghost"
              icon={<Keyboard className="w-3 h-3 shrink-0" />}
              onClick={() => onRdpAction("ctrl_alt_end")}
              title="Envoyer Ctrl+Alt+Fin"
            >
              Ctrl+Alt+Fin
            </Button>
            <Button
              size="xs"
              variant="ghost"
              icon={<Maximize2 className="w-3 h-3 text-indigo-400 shrink-0" />}
              onClick={() => onRdpAction("fullscreen")}
              title="Basculer en plein écran RDP"
            >
              Plein écran
            </Button>
            <Button
              size="xs"
              variant="ghost"
              icon={<Monitor className="w-3 h-3 text-sky-400 shrink-0" />}
              onClick={() => onRdpAction("multimon_mstsc")}
              title="Ouvrir en multi-écrans natif Windows (mstsc)"
            >
              Multi-écrans (mstsc)
            </Button>
          </>
        )}

        <Button
          size="xs"
          variant="ghost"
          icon={<Copy className="w-3 h-3 shrink-0" />}
          onClick={() => onCopyHost(session.host)}
          title="Copier l'hôte"
        >
          Hôte
        </Button>
        <Button
          size="xs"
          variant="ghost"
          icon={<KeyRound className="w-3 h-3 shrink-0" />}
          onClick={() => onCopyPassword(session.connection_id)}
          title={`Copier le secret (${clipboardClearSecs}s)`}
        >
          Secret
        </Button>
        {connection?.connection.wol && (
          <Button
            size="xs"
            variant="ghost"
            icon={<Power className="w-3 h-3 text-sky-400 shrink-0" />}
            onClick={() => onSendWol(connection)}
            title={`Wake-on-LAN (${connection.connection.wol.mac})`}
          >
            WoL
          </Button>
        )}
        <Button
          size="xs"
          variant={drawer === "notes" ? "secondary" : "ghost"}
          icon={<StickyNote className="w-3 h-3 shrink-0" />}
          onClick={onToggleNotes}
          title="Notes rapides"
        >
          Notes
        </Button>
        <Button
          size="xs"
          variant="ghost"
          icon={<RefreshCw className="w-3 h-3 shrink-0" />}
          onClick={onReconnect}
          title={
            isSsh
              ? "Reconnecter SSH"
              : isFiles
                ? "Reconnecter le serveur de fichiers"
                : isRdp
                  ? "Reconnecter RDP"
                  : "Réinitialiser la session"
          }
        />
        {!isDetached && onSplitHorizontal && (
          <Button
            size="xs"
            variant="ghost"
            icon={<Columns2 className="w-3 h-3 shrink-0" />}
            onClick={() => onSplitHorizontal(session.session_id)}
            title="Split côte à côte"
          />
        )}
        {!isDetached && onDetach && (
          <Button
            size="xs"
            variant="ghost"
            icon={<ExternalLink className="w-3 h-3 shrink-0" />}
            onClick={() => onDetach(session.session_id)}
            title="Détacher dans une fenêtre dédiée"
          />
        )}
        <Button
          size="xs"
          variant="ghost"
          icon={<X className="w-3 h-3 text-rose-400 shrink-0" />}
          onClick={() => onClose(session.session_id)}
          title="Fermer la session"
        />
      </div>
    </div>
  );
}
