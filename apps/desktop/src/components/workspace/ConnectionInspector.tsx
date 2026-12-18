import { useEffect, useState } from "react";
import {
  Copy,
  CopyPlus,
  Edit3,
  KeyRound,
  Lock,
  Play,
  Power,
  Star,
  Trash2,
  X,
} from "lucide-react";
import { formatHostPort } from "../../lib/protocols";
import { formatRelativeTime } from "../../lib/tree";
import type {
  HostProbeResult,
  MergedConnection,
  UiDensity,
  VaultSummary,
  WolWatchState,
} from "../../types/models";
import { PillBadge, ProtocolBadge } from "../ui/Badge";
import { Button } from "../ui/Button";
import { InspectorNetworkPanel } from "./InspectorNetworkPanel";
import { InspectorTransferAndNotes } from "./InspectorTransferAndNotes";

interface ConnectionInspectorProps {
  item: MergedConnection | null;
  probe?: HostProbeResult;
  wolWatch?: WolWatchState;
  vault?: VaultSummary;
  otherVaults: VaultSummary[];
  density: UiDensity;
  clipboardClearSecs: number;
  onClose: () => void;
  onConnect: (item: MergedConnection) => void;
  onSendWol: (item: MergedConnection) => void;
  onProbeOne: (connId: string) => void;
  onOpenNetworkDiag: (item: MergedConnection) => void;
  onWakeAndWait: (item: MergedConnection) => void;
  onCancelWake: (connId: string) => void;
  onCopyHost: (host: string) => void;
  onCopyPassword: (connId: string) => void;
  onToggleFavorite: (id: string, current: boolean) => void;
  onSavePersonalNotes: (item: MergedConnection, notes: string) => Promise<void>;
  onSaveSharedNotes: (item: MergedConnection, notes: string) => Promise<void>;
  onEdit: (item: MergedConnection) => void;
  onDuplicate: (id: string) => void;
  onMoveToVault: (connId: string, targetVaultId: string) => void;
  onDuplicateToVault: (connId: string, targetVaultId: string) => void;
  onDelete: (item: MergedConnection) => void;
}

export function ConnectionInspector({
  item,
  probe,
  wolWatch,
  vault,
  otherVaults,
  density,
  clipboardClearSecs,
  onClose,
  onConnect,
  onSendWol,
  onProbeOne,
  onOpenNetworkDiag,
  onWakeAndWait,
  onCancelWake,
  onCopyHost,
  onCopyPassword,
  onToggleFavorite,
  onSavePersonalNotes,
  onSaveSharedNotes,
  onEdit,
  onDuplicate,
  onMoveToVault,
  onDuplicateToVault,
  onDelete,
}: ConnectionInspectorProps) {
  const [noteTab, setNoteTab] = useState<"shared" | "personal">("personal");
  const [sharedDraft, setSharedDraft] = useState("");
  const [personalDraft, setPersonalDraft] = useState("");
  const [savingNotes, setSavingNotes] = useState(false);

  useEffect(() => {
    if (!item) return;
    setSharedDraft(item.connection.notes_markdown);
    setPersonalDraft(item.personal_notes_markdown ?? "");
    setNoteTab(
      item.personal_notes_markdown || item.source_vault_kind === "shared"
        ? "personal"
        : "shared",
    );
  }, [item]);

  if (!item) return null;

  const isReadOnlyShared = Boolean(vault?.is_read_only);
  const endpoint = formatHostPort(
    item.connection.host,
    item.connection.protocol,
    item.connection.port,
  );

  const handleSaveNotes = async () => {
    setSavingNotes(true);
    try {
      if (noteTab === "personal") {
        await onSavePersonalNotes(item, personalDraft);
      } else {
        await onSaveSharedNotes(item, sharedDraft);
      }
    } finally {
      setSavingNotes(false);
    }
  };

  const compact = density === "compact";
  const isStarred = item.is_favorite || item.is_pinned;

  return (
    <aside
      className={`${
        compact ? "w-72 xl:w-80" : "w-80 xl:w-96"
      } shrink-0 h-full border-l border-[var(--border-subtle)] bg-[var(--bg-sidebar)] flex flex-col`}
    >
      <div
        className={`${
          compact ? "px-3 py-2" : "px-4 py-3"
        } border-b border-[var(--border-subtle)] flex items-start justify-between gap-2`}
      >
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <ProtocolBadge protocol={item.connection.protocol} />
            <h2 className="text-sm font-semibold text-[var(--text-primary)] truncate">
              {item.connection.name}
            </h2>
          </div>
          <div className="font-mono-code text-xs text-[var(--text-secondary)] mt-1 allow-select truncate">
            {endpoint}
          </div>
        </div>
        <div className="flex items-center gap-1 shrink-0">
          <button
            type="button"
            onClick={() => onToggleFavorite(item.connection.id, isStarred)}
            title={isStarred ? "Retirer des favoris / épinglés" : "Marquer favori & épingler"}
            className="p-1 rounded hover:bg-[var(--bg-surface-hover)] cursor-pointer"
          >
            <Star
              className={`w-3.5 h-3.5 ${
                isStarred ? "text-amber-400 fill-amber-400" : "text-[var(--text-muted)]"
              }`}
            />
          </button>
          <button
            type="button"
            onClick={onClose}
            className="p-1 rounded text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>
      </div>

      <div
        className={`flex-1 overflow-y-auto ${compact ? "p-3 gap-2.5" : "p-4 gap-4"} flex flex-col`}
      >
        <div className="flex flex-wrap gap-1.5">
          <PillBadge tone={item.source_vault_kind === "shared" ? "neutral" : "indigo"}>
            {vault?.name ?? (item.source_vault_kind === "shared" ? "Partagé" : "Perso")}
          </PillBadge>
          {item.is_personal_in_shared && (
            <PillBadge tone="indigo">
              <Lock className="w-2.5 h-2.5" />
              Perso dans dossier partagé
            </PillBadge>
          )}
          {item.is_orphaned_parent && <PillBadge tone="amber">Parent absent</PillBadge>}
        </div>

        <div className="grid grid-cols-2 gap-2">
          <Button
            variant="primary"
            icon={<Play className="w-3.5 h-3.5 shrink-0" />}
            onClick={() => onConnect(item)}
            className="col-span-2"
          >
            Connecter
          </Button>
          <Button
            variant="secondary"
            icon={<Copy className="w-3.5 h-3.5 shrink-0" />}
            onClick={() => onCopyHost(item.connection.host)}
            className="min-w-0"
          >
            <span className="truncate">Copier l'hôte</span>
          </Button>
          <Button
            variant="secondary"
            icon={<KeyRound className="w-3.5 h-3.5 shrink-0" />}
            onClick={() => onCopyPassword(item.connection.id)}
            className="min-w-0"
          >
            <span className="truncate">Secret ({clipboardClearSecs}s)</span>
          </Button>
          {item.connection.wol && (
            <Button
              variant="secondary"
              icon={<Power className="w-3.5 h-3.5 text-sky-400 shrink-0" />}
              onClick={() => onSendWol(item)}
              title={`Envoyer Wake-on-LAN (${item.connection.wol.mac})`}
              className="col-span-2 min-w-0"
            >
              <span className="truncate">Wake-on-LAN ({item.connection.wol.mac})</span>
            </Button>
          )}
        </div>

        <InspectorNetworkPanel
          item={item}
          probe={probe}
          wolWatch={wolWatch}
          onProbeOne={onProbeOne}
          onOpenNetworkDiag={onOpenNetworkDiag}
          onWakeAndWait={onWakeAndWait}
          onCancelWake={onCancelWake}
        />

        <div className="rounded-lg bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-3 flex flex-col gap-2 text-xs">
          <DetailRow label="Utilisateur" value={item.connection.username ?? "—"} mono />
          <DetailRow
            label="Identifiant lié"
            value={
              item.override_credential_id
                ? `${item.credential_name ?? "Perso"} (surcharge)`
                : item.credential_name ?? (item.has_inline_secret ? "Secret inline" : "—")
            }
          />
          <DetailRow label="Dernière connexion" value={formatRelativeTime(item.last_connected_at)} />
          <ProtocolDetails item={item} />
        </div>

        <InspectorTransferAndNotes
          connectionId={item.connection.id}
          otherVaults={otherVaults}
          noteTab={noteTab}
          sharedDraft={sharedDraft}
          personalDraft={personalDraft}
          isReadOnlyShared={isReadOnlyShared}
          savingNotes={savingNotes}
          onChangeNoteTab={setNoteTab}
          onChangeSharedDraft={setSharedDraft}
          onChangePersonalDraft={setPersonalDraft}
          onSaveNotes={() => void handleSaveNotes()}
          onDuplicateToVault={onDuplicateToVault}
          onMoveToVault={onMoveToVault}
        />

        {item.tag_names.length > 0 && (
          <div className="flex flex-wrap gap-1">
            {item.tag_names.map((t) => (
              <PillBadge key={t}>#{t}</PillBadge>
            ))}
          </div>
        )}
      </div>

      <div className="px-4 py-2.5 border-t border-[var(--border-subtle)] flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5 min-w-0">
          <Button size="xs" icon={<Edit3 className="w-3 h-3" />} onClick={() => onEdit(item)}>
            Modifier
          </Button>
          <Button
            size="xs"
            icon={<CopyPlus className="w-3 h-3" />}
            onClick={() => onDuplicate(item.connection.id)}
          >
            Dupliquer
          </Button>
        </div>
        <Button
          size="xs"
          variant="danger"
          icon={<Trash2 className="w-3 h-3" />}
          onClick={() => onDelete(item)}
        >
          Supprimer
        </Button>
      </div>
    </aside>
  );
}

function DetailRow({ label, value, mono = false }: { label: string; value: string; mono?: boolean }) {
  return (
    <div className="flex items-center justify-between gap-2">
      <span className="text-[var(--text-muted)] shrink-0">{label}</span>
      <span className={`text-[var(--text-primary)] truncate allow-select ${mono ? "font-mono-code" : ""}`}>
        {value}
      </span>
    </div>
  );
}

function ProtocolDetails({ item }: { item: MergedConnection }) {
  const cfg = item.connection.protocol_config;
  switch (cfg.type) {
    case "rdp":
      return (
        <>
          <DetailRow label="Domaine RDP" value={cfg.domain ?? "—"} mono />
          <DetailRow label="Gateway" value={cfg.gateway_host ?? "—"} mono />
          <DetailRow
            label="Affichage"
            value={cfg.multi_monitor ? "Multi-écrans" : cfg.dynamic_resolution ? "Dynamique" : "Fixe"}
          />
        </>
      );
    case "ssh":
      return (
        <>
          <DetailRow label="Jump Host" value={cfg.jump_host ?? "—"} mono />
          <DetailRow label="Tunnels" value={String(cfg.port_forwards.length)} mono />
        </>
      );
    case "file_transfer":
      return (
        <>
          <DetailRow label="Chemin initial" value={cfg.initial_remote_path ?? "/"} mono />
          <DetailRow label="Mode" value={cfg.passive_mode ? "Passif" : "Actif"} />
        </>
      );
    case "web":
      return <DetailRow label="URL" value={cfg.url} mono />;
    case "external_app":
      return <DetailRow label="ID distant" value={cfg.remote_id || item.connection.host} mono />;
  }
}
