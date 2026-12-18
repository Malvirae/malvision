import { useEffect, useRef } from "react";
import { createPortal } from "react-dom";
import {
  Activity,
  ArrowRightLeft,
  Copy,
  CopyPlus,
  Edit3,
  FolderPlus,
  KeyRound,
  Pin,
  PinOff,
  Play,
  Plus,
  Power,
  RefreshCw,
  Star,
  Trash2,
} from "lucide-react";
import { useViewportMenuPosition } from "../../hooks/useViewportMenuPosition";
import type { MergedConnection, MergedFolder, VaultSummary } from "../../types/models";

export type ContextMenuState =
  | { kind: "connection"; item: MergedConnection; x: number; y: number }
  | { kind: "folder"; item: MergedFolder; x: number; y: number }
  | null;

interface ContextMenuProps {
  menu: ContextMenuState;
  clipboardClearSecs: number;
  writableVaults: VaultSummary[];
  onClose: () => void;
  onConnect: (item: MergedConnection) => void;
  onTogglePin: (kind: "connection" | "folder", id: string, current: boolean) => void;
  onToggleFavorite: (kind: "connection" | "folder", id: string, current: boolean) => void;
  onSendWol: (item: MergedConnection) => void;
  onWakeAndWait: (item: MergedConnection) => void;
  onProbeConnection: (connId: string) => void;
  onOpenNetworkDiag: (item: MergedConnection) => void;
  onCopyHost: (host: string) => void;
  onCopyPassword: (connId: string) => void;
  onDuplicateConnection: (connId: string) => void;
  onMoveToVault: (connId: string, targetVaultId: string) => void;
  onDuplicateToVault: (connId: string, targetVaultId: string) => void;
  onEditConnection: (item: MergedConnection) => void;
  onDeleteConnection: (item: MergedConnection) => void;
  onNewConnectionInFolder: (folderId: string, vaultId: string) => void;
  onNewSubfolder: (parentId: string, vaultId: string) => void;
  onEditFolder: (item: MergedFolder) => void;
  onDeleteFolder: (item: MergedFolder) => void;
}

export function ContextMenu({
  menu,
  clipboardClearSecs,
  writableVaults,
  onClose,
  onConnect,
  onTogglePin,
  onToggleFavorite,
  onSendWol,
  onWakeAndWait,
  onProbeConnection,
  onOpenNetworkDiag,
  onCopyHost,
  onCopyPassword,
  onDuplicateConnection,
  onMoveToVault,
  onDuplicateToVault,
  onEditConnection,
  onDeleteConnection,
  onNewConnectionInFolder,
  onNewSubfolder,
  onEditFolder,
  onDeleteFolder,
}: ContextMenuProps) {
  const ref = useRef<HTMLDivElement>(null);
  const pos = useViewportMenuPosition(Boolean(menu), menu?.x ?? 0, menu?.y ?? 0, ref);

  useEffect(() => {
    if (!menu) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [menu, onClose]);

  if (!menu) return null;

  return createPortal(
    <>
      <div
        className="fixed inset-0 z-[9998]"
        onMouseDown={onClose}
        onContextMenu={(e) => {
          e.preventDefault();
          onClose();
        }}
      />
      <div
        ref={ref}
        className="lg-menu glass-modal-in z-[9999] w-56 rounded-2xl py-1.5 text-xs"
        style={{ position: "fixed", left: pos.left, top: pos.top }}
      >
      {menu.kind === "connection" ? (
        <>
          <MenuRow
            icon={<Play className="w-3.5 h-3.5 text-emerald-400" />}
            label="Connecter"
            onClick={() => {
              onConnect(menu.item);
              onClose();
            }}
          />
          {(() => {
            const isStarred = menu.item.is_favorite || menu.item.is_pinned;
            return (
              <MenuRow
                icon={
                  <Star
                    className={`w-3.5 h-3.5 ${
                      isStarred ? "text-amber-400 fill-amber-400" : ""
                    }`}
                  />
                }
                label={isStarred ? "Retirer des favoris / épinglés" : "Favori & Épingler"}
                onClick={() => {
                  onToggleFavorite("connection", menu.item.connection.id, isStarred);
                  onClose();
                }}
              />
            );
          })()}
          {menu.item.connection.wol && (
            <>
              <MenuRow
                icon={<Power className="w-3.5 h-3.5 text-sky-400" />}
                label="Wake-on-LAN"
                onClick={() => {
                  onSendWol(menu.item);
                  onClose();
                }}
              />
              <MenuRow
                icon={<Power className="w-3.5 h-3.5 text-emerald-400" />}
                label="Réveiller & attendre (WoL)"
                onClick={() => {
                  onWakeAndWait(menu.item);
                  onClose();
                }}
              />
            </>
          )}
          <MenuRow
            icon={<RefreshCw className="w-3.5 h-3.5 text-emerald-400" />}
            label="Vérifier le statut"
            onClick={() => {
              onProbeConnection(menu.item.connection.id);
              onClose();
            }}
          />
          <MenuRow
            icon={<Activity className="w-3.5 h-3.5 text-sky-400" />}
            label="Diagnostic réseau…"
            onClick={() => {
              onOpenNetworkDiag(menu.item);
              onClose();
            }}
          />
          <MenuSep />
          <MenuRow
            icon={<Copy className="w-3.5 h-3.5" />}
            label="Copier l'hôte"
            onClick={() => {
              onCopyHost(menu.item.connection.host);
              onClose();
            }}
          />
          <MenuRow
            icon={<KeyRound className="w-3.5 h-3.5" />}
            label={`Copier le mot de passe (${clipboardClearSecs}s)`}
            onClick={() => {
              onCopyPassword(menu.item.connection.id);
              onClose();
            }}
          />
          <MenuSep />
          <MenuRow
            icon={<CopyPlus className="w-3.5 h-3.5" />}
            label="Dupliquer"
            onClick={() => {
              onDuplicateConnection(menu.item.connection.id);
              onClose();
            }}
          />
          {writableVaults
            .filter((v) => v.id !== menu.item.source_vault_id)
            .map((v) => (
              <div key={v.id}>
                <MenuRow
                  icon={<CopyPlus className="w-3.5 h-3.5 text-indigo-400" />}
                  label={`Dupliquer vers « ${v.name} »`}
                  onClick={() => {
                    onDuplicateToVault(menu.item.connection.id, v.id);
                    onClose();
                  }}
                />
                <MenuRow
                  icon={<ArrowRightLeft className="w-3.5 h-3.5 text-sky-400" />}
                  label={`Déplacer vers « ${v.name} »`}
                  onClick={() => {
                    onMoveToVault(menu.item.connection.id, v.id);
                    onClose();
                  }}
                />
              </div>
            ))}
          <MenuRow
            icon={<Edit3 className="w-3.5 h-3.5" />}
            label="Modifier"
            onClick={() => {
              onEditConnection(menu.item);
              onClose();
            }}
          />
          <MenuRow
            icon={<Trash2 className="w-3.5 h-3.5 text-rose-400" />}
            label="Supprimer"
            danger
            onClick={() => {
              onDeleteConnection(menu.item);
              onClose();
            }}
          />
        </>
      ) : (
        <>
          <MenuRow
            icon={<Plus className="w-3.5 h-3.5 text-[var(--accent-hover)]" />}
            label="Nouvelle connexion ici"
            onClick={() => {
              onNewConnectionInFolder(menu.item.folder.id, menu.item.source_vault_id);
              onClose();
            }}
          />
          <MenuRow
            icon={<FolderPlus className="w-3.5 h-3.5" />}
            label="Nouveau sous-dossier"
            onClick={() => {
              onNewSubfolder(menu.item.folder.id, menu.item.source_vault_id);
              onClose();
            }}
          />
          <MenuSep />
          <MenuRow
            icon={
              menu.item.is_pinned ? (
                <PinOff className="w-3.5 h-3.5" />
              ) : (
                <Pin className="w-3.5 h-3.5" />
              )
            }
            label={menu.item.is_pinned ? "Désépingler le dossier" : "Épingler le dossier"}
            onClick={() => {
              onTogglePin("folder", menu.item.folder.id, menu.item.is_pinned);
              onClose();
            }}
          />
          <MenuRow
            icon={
              <Star
                className={`w-3.5 h-3.5 ${
                  menu.item.is_favorite ? "text-amber-400 fill-amber-400" : ""
                }`}
              />
            }
            label={menu.item.is_favorite ? "Retirer des favoris" : "Favori"}
            onClick={() => {
              onToggleFavorite("folder", menu.item.folder.id, menu.item.is_favorite);
              onClose();
            }}
          />
          <MenuSep />
          <MenuRow
            icon={<Edit3 className="w-3.5 h-3.5" />}
            label="Modifier"
            onClick={() => {
              onEditFolder(menu.item);
              onClose();
            }}
          />
          <MenuRow
            icon={<Trash2 className="w-3.5 h-3.5 text-rose-400" />}
            label="Supprimer"
            danger
            onClick={() => {
              onDeleteFolder(menu.item);
              onClose();
            }}
          />
        </>
      )}
      </div>
    </>,
    document.body,
  );
}

function MenuRow({
  icon,
  label,
  danger = false,
  onClick,
}: {
  icon: React.ReactNode;
  label: string;
  danger?: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`motion-fast w-full flex items-center gap-2 px-3 py-1.5 text-left cursor-pointer ${
        danger
          ? "text-rose-400 hover:bg-rose-500/15"
          : "text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
      }`}
    >
      {icon}
      <span className="truncate">{label}</span>
    </button>
  );
}

function MenuSep() {
  return <div className="my-1 border-t border-[var(--border-subtle)]" />;
}
