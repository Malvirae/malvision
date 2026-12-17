import { useEffect, useState } from "react";
import {
  ArrowRightLeft,
  Copy,
  CopyPlus,
  Edit3,
  KeyRound,
  Lock,
  Pin,
  Play,
  Power,
  Save,
  Star,
  Trash2,
  X,
} from "lucide-react";
import { formatHostPort } from "../../lib/protocols";
import { formatRelativeTime } from "../../lib/tree";
import type { MergedConnection, UiDensity, VaultSummary } from "../../types/models";
import { PillBadge, ProtocolBadge } from "../ui/Badge";
import { Button } from "../ui/Button";

interface ConnectionInspectorProps {
  item: MergedConnection | null;
  vault?: VaultSummary;
  otherVaults: VaultSummary[];
  density: UiDensity;
  clipboardClearSecs: number;
  onClose: () => void;
  onConnect: (item: MergedConnection) => void;
  onSendWol: (item: MergedConnection) => void;
  onCopyHost: (host: string) => void;
  onCopyPassword: (connId: string) => void;
  onToggleFavorite: (id: string, current: boolean) => void;
  onTogglePin: (id: string, current: boolean) => void;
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
  vault,
  otherVaults,
  density,
  clipboardClearSecs,
  onClose,
  onConnect,
  onSendWol,
  onCopyHost,
  onCopyPassword,
  onToggleFavorite,
  onTogglePin,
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
            onClick={() => onTogglePin(item.connection.id, item.is_pinned)}
            title={item.is_pinned ? "Désépingler" : "Épingler"}
            className="p-1 rounded hover:bg-[var(--bg-surface-hover)] cursor-pointer"
          >
            <Pin
              className={`w-3.5 h-3.5 ${
                item.is_pinned ? "text-[var(--accent-hover)]" : "text-[var(--text-muted)]"
              }`}
            />
          </button>
          <button
            type="button"
            onClick={() => onToggleFavorite(item.connection.id, item.is_favorite)}
            title={item.is_favorite ? "Retirer des favoris" : "Favori"}
            className="p-1 rounded hover:bg-[var(--bg-surface-hover)] cursor-pointer"
          >
            <Star
              className={`w-3.5 h-3.5 ${
                item.is_favorite ? "text-amber-400 fill-amber-400" : "text-[var(--text-muted)]"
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

      <div className={`flex-1 overflow-y-auto ${compact ? "p-3 gap-2.5" : "p-4 gap-4"} flex flex-col`}>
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
            icon={<Play className="w-3.5 h-3.5" />}
            onClick={() => onConnect(item)}
            className="col-span-2 h-8"
          >
            Connecter
          </Button>
          <Button
            variant="secondary"
            icon={<Copy className="w-3.5 h-3.5" />}
            onClick={() => onCopyHost(item.connection.host)}
          >
            Copier l'hôte
          </Button>
          <Button
            variant="secondary"
            icon={<KeyRound className="w-3.5 h-3.5" />}
            onClick={() => onCopyPassword(item.connection.id)}
          >
            Secret ({clipboardClearSecs}s)
          </Button>
          {item.connection.wol && (
            <Button
              variant="secondary"
              icon={<Power className="w-3.5 h-3.5 text-sky-400" />}
              onClick={() => onSendWol(item)}
              className="col-span-2"
            >
              Envoyer Wake-on-LAN ({item.connection.wol.mac})
            </Button>
          )}
        </div>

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

        {otherVaults.length > 0 && (
          <div className="rounded-lg bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-2.5 flex flex-col gap-1.5">
            <span className="text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
              Transfert multi-coffres
            </span>
            <div className="flex flex-wrap gap-1.5">
              {otherVaults.map((v) => (
                <div key={v.id} className="flex items-center gap-1">
                  <Button
                    size="xs"
                    icon={<CopyPlus className="w-3 h-3 text-indigo-400" />}
                    onClick={() => onDuplicateToVault(item.connection.id, v.id)}
                  >
                    Dupliquer → {v.name}
                  </Button>
                  <Button
                    size="xs"
                    icon={<ArrowRightLeft className="w-3 h-3 text-sky-400" />}
                    onClick={() => onMoveToVault(item.connection.id, v.id)}
                  >
                    Déplacer → {v.name}
                  </Button>
                </div>
              ))}
            </div>
          </div>
        )}

        {item.tag_names.length > 0 && (
          <div className="flex flex-wrap gap-1">
            {item.tag_names.map((t) => (
              <PillBadge key={t}>#{t}</PillBadge>
            ))}
          </div>
        )}

        <div className="flex flex-col gap-2">
          <div className="flex items-center justify-between">
            <div className="inline-flex rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] p-0.5 text-[11px]">
              <button
                type="button"
                onClick={() => setNoteTab("shared")}
                className={`px-2 py-0.5 rounded cursor-pointer ${
                  noteTab === "shared"
                    ? "bg-[var(--bg-surface-hover)] text-[var(--text-primary)] font-medium"
                    : "text-[var(--text-secondary)]"
                }`}
              >
                Notes partagées
              </button>
              <button
                type="button"
                onClick={() => setNoteTab("personal")}
                className={`px-2 py-0.5 rounded cursor-pointer ${
                  noteTab === "personal"
                    ? "bg-[var(--bg-surface-hover)] text-[var(--text-primary)] font-medium"
                    : "text-[var(--text-secondary)]"
                }`}
              >
                Mes notes perso 🔒
              </button>
            </div>

            <Button
              size="xs"
              variant="ghost"
              disabled={savingNotes || (noteTab === "shared" && isReadOnlyShared)}
              icon={<Save className="w-3 h-3" />}
              onClick={() => void handleSaveNotes()}
            >
              Enregistrer
            </Button>
          </div>

          <textarea
            rows={5}
            readOnly={noteTab === "shared" && isReadOnlyShared}
            value={noteTab === "personal" ? personalDraft : sharedDraft}
            onChange={(e) =>
              noteTab === "personal"
                ? setPersonalDraft(e.target.value)
                : setSharedDraft(e.target.value)
            }
            placeholder={
              noteTab === "personal"
                ? "Notes privées (stockées uniquement dans votre coffre personnel)…"
                : "Notes techniques partagées…"
            }
            className="w-full p-2.5 rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] focus:border-[var(--accent)] focus:outline-none text-xs text-[var(--text-primary)] resize-y"
          />
        </div>
      </div>

      <div className="px-4 py-2.5 border-t border-[var(--border-subtle)] flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5">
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
      <span className="text-[var(--text-muted)]">{label}</span>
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
