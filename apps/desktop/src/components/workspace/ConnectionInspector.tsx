import { useEffect, useState } from "react";
import {
  Activity,
  Check,
  Copy,
  CopyPlus,
  Edit3,
  KeyRound,
  Lock,
  Play,
  Power,
  Star,
  Trash2,
  User,
  Users,
  X,
} from "lucide-react";
import { formatHostPort, getProtocolMeta } from "../../lib/protocols";
import type {
  HostProbeResult,
  MergedConnection,
  VaultSummary,
  WolWatchState,
} from "../../types/models";
import { PillBadge, ProtocolBadge } from "../ui/Badge";
import { Button } from "../ui/Button";
import { InspectorMetadataSection } from "./InspectorMetadataSection";
import { InspectorNetworkPanel } from "./InspectorNetworkPanel";
import { InspectorTransferAndNotes } from "./InspectorTransferAndNotes";

interface ConnectionInspectorProps {
  item: MergedConnection | null;
  probe?: HostProbeResult;
  wolWatch?: WolWatchState;
  vault?: VaultSummary;
  otherVaults: VaultSummary[];
  clipboardClearSecs: number;
  selectedTag: string | null;
  onClickTag: (tag: string) => void;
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
  clipboardClearSecs,
  selectedTag,
  onClickTag,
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
  const [copiedKey, setCopiedKey] = useState<"host" | "secret" | null>(null);
  const [starPopKey, setStarPopKey] = useState(0);

  useEffect(() => {
    if (!item) return;
    setSharedDraft(item.connection.notes_markdown);
    setPersonalDraft(item.personal_notes_markdown ?? "");
    setNoteTab(
      item.personal_notes_markdown || item.source_vault_kind === "shared"
        ? "personal"
        : "shared",
    );
    setCopiedKey(null);
  }, [item]);

  if (!item) return null;

  const isReadOnlyShared = Boolean(vault?.is_read_only);
  const meta = getProtocolMeta(item.connection.protocol);
  const endpoint = formatHostPort(
    item.connection.host,
    item.connection.protocol,
    item.connection.port,
  );
  const isStarred = item.is_favorite || item.is_pinned;

  const triggerCopied = (kind: "host" | "secret") => {
    setCopiedKey(kind);
    window.setTimeout(() => setCopiedKey((cur) => (cur === kind ? null : cur)), 1300);
  };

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

  return (
    <aside
      key={item.connection.id}
      className="lg-island inspector-slide-in w-80 xl:w-[348px] shrink-0 h-full rounded-[22px] overflow-hidden flex flex-col"
    >
      <div
        aria-hidden
        className="h-[2px] w-full shrink-0"
        style={{
          background: `linear-gradient(90deg, transparent 5%, ${meta.accent} 50%, transparent 95%)`,
          boxShadow: `0 0 18px ${meta.accent}`,
        }}
      />

      <div
        style={{
          background: `linear-gradient(180deg, ${meta.softBg} 0%, transparent 100%)`,
        }}
        className="relative z-10 px-4 py-3 border-b border-[var(--border-subtle)] flex flex-col gap-2"
      >
        <div className="flex items-start justify-between gap-2">
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <ProtocolBadge protocol={item.connection.protocol} />
              <h2 className="text-sm font-semibold text-[var(--text-primary)] truncate">
                {item.connection.name}
              </h2>
            </div>
            <button
              type="button"
              onClick={() => {
                onCopyHost(item.connection.host);
                triggerCopied("host");
              }}
              title="Cliquer pour copier l'hôte"
              className="mt-1 inline-flex items-center gap-1.5 font-mono-code text-xs text-[var(--text-secondary)] hover:text-[var(--text-primary)] cursor-pointer max-w-full"
            >
              <span className="truncate">{endpoint}</span>
              {copiedKey === "host" ? (
                <Check className="w-3 h-3 text-emerald-400 check-pop shrink-0" />
              ) : (
                <Copy className="w-3 h-3 opacity-55 shrink-0" />
              )}
            </button>
          </div>
          <div className="flex items-center gap-1 shrink-0">
            <button
              key={starPopKey}
              type="button"
              onClick={() => {
                setStarPopKey((k) => k + 1);
                onToggleFavorite(item.connection.id, isStarred);
              }}
              title={isStarred ? "Retirer des favoris" : "Ajouter aux favoris"}
              className="p-1.5 rounded-full hover:bg-[var(--lg-card-hover-bg)] cursor-pointer"
            >
              <Star
                className={`w-3.5 h-3.5 star-pop ${
                  isStarred
                    ? "text-amber-400 fill-amber-400 drop-shadow-[0_0_8px_rgba(251,191,36,0.65)]"
                    : "text-[var(--text-muted)]"
                }`}
              />
            </button>
            <button
              type="button"
              onClick={onClose}
              className="p-1.5 rounded-full text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)] cursor-pointer"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        <div className="flex flex-wrap gap-1.5">
          <PillBadge tone={item.source_vault_kind === "shared" ? "neutral" : "indigo"}>
            <span className="inline-flex items-center gap-1">
              {item.source_vault_kind === "shared" ? (
                <Users className="w-2.5 h-2.5 shrink-0 opacity-80" />
              ) : (
                <User className="w-2.5 h-2.5 shrink-0 opacity-80" />
              )}
              <span>{item.vault_name || vault?.name || "Coffre"}</span>
            </span>
          </PillBadge>
          {item.is_personal_in_shared && (
            <PillBadge tone="indigo">
              <Lock className="w-2.5 h-2.5 shrink-0" />
              <span className="truncate max-w-44">
                {item.vault_name || "Perso"} dans dossier partagé
              </span>
            </PillBadge>
          )}
          {item.is_orphaned_parent && <PillBadge tone="amber">Parent absent</PillBadge>}
        </div>
      </div>

      <div className="relative z-10 flex-1 overflow-y-auto px-4 flex flex-col">
        <div className="py-3 border-b border-[var(--border-subtle)] flex flex-col gap-2">
          <Button
            variant="primary"
            icon={<Play className="w-3.5 h-3.5 shrink-0" />}
            onClick={() => onConnect(item)}
            className="w-full"
          >
            Connecter
          </Button>
          <div className={`grid gap-1.5 ${item.connection.wol ? "grid-cols-4" : "grid-cols-3"}`}>
            <Button
              size="xs"
              variant="secondary"
              icon={
                copiedKey === "host" ? (
                  <Check className="w-3 h-3 text-emerald-400 check-pop shrink-0" />
                ) : (
                  <Copy className="w-3 h-3 shrink-0" />
                )
              }
              onClick={() => {
                onCopyHost(item.connection.host);
                triggerCopied("host");
              }}
              title="Copier l'hôte"
              className="min-w-0"
            >
              <span className="truncate">Hôte</span>
            </Button>
            <Button
              size="xs"
              variant="secondary"
              icon={
                copiedKey === "secret" ? (
                  <Check className="w-3 h-3 text-emerald-400 check-pop shrink-0" />
                ) : (
                  <KeyRound className="w-3 h-3 shrink-0" />
                )
              }
              onClick={() => {
                onCopyPassword(item.connection.id);
                triggerCopied("secret");
              }}
              title={`Copier le secret (${clipboardClearSecs}s)`}
              className="min-w-0"
            >
              <span className="truncate">Secret</span>
            </Button>
            <Button
              size="xs"
              variant="secondary"
              icon={<Activity className="w-3 h-3 text-emerald-400 shrink-0" />}
              onClick={() => onOpenNetworkDiag(item)}
              title="Diagnostic réseau"
              className="min-w-0"
            >
              <span className="truncate">Diag</span>
            </Button>
            {item.connection.wol && (
              <Button
                size="xs"
                variant="secondary"
                icon={<Power className="w-3 h-3 text-sky-400 shrink-0" />}
                onClick={() => onSendWol(item)}
                title={`Envoyer Wake-on-LAN (${item.connection.wol.mac})`}
                className="min-w-0"
              >
                <span className="truncate">WoL</span>
              </Button>
            )}
          </div>
        </div>

        <InspectorNetworkPanel
          item={item}
          probe={probe}
          wolWatch={wolWatch}
          onProbeOne={onProbeOne}
          onWakeAndWait={onWakeAndWait}
          onCancelWake={onCancelWake}
        />

        <InspectorMetadataSection
          item={item}
          selectedTag={selectedTag}
          onClickTag={onClickTag}
        />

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
      </div>

      <div className="relative z-10 px-4 py-3 border-t border-[var(--border-subtle)] flex items-center justify-between gap-2">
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
