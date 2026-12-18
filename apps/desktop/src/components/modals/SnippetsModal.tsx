import { useMemo, useState } from "react";
import { Code2, Copy, Edit3, Plus, Trash2, User, Users } from "lucide-react";
import { PROTOCOLS } from "../../lib/protocols";
import type { Protocol, Snippet, VaultSummary } from "../../types/models";
import type { CreateSnippetRequest, UpdateSnippetRequest } from "../../types/requests";
import { PillBadge, ProtocolBadge } from "../ui/Badge";
import { Button } from "../ui/Button";
import { Input, TextArea } from "../ui/Input";
import { Modal } from "../ui/Modal";

interface SnippetsModalProps {
  open: boolean;
  snippets: Snippet[];
  vaults: VaultSummary[];
  personalVaultId: string;
  onClose: () => void;
  onCreate: (req: CreateSnippetRequest) => Promise<void>;
  onUpdate: (req: UpdateSnippetRequest) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
  onCopyCommand: (cmd: string) => void;
}

export function SnippetsModal({
  open,
  snippets,
  vaults,
  personalVaultId,
  onClose,
  onCreate,
  onUpdate,
  onDelete,
  onCopyCommand,
}: SnippetsModalProps) {
  const [editing, setEditing] = useState<Snippet | null>(null);
  const [vaultFilter, setVaultFilter] = useState<string>("all");
  const [vaultId, setVaultId] = useState(personalVaultId);
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [command, setCommand] = useState("");
  const [protocolFilter, setProtocolFilter] = useState<Protocol | "">("ssh");
  const [busy, setBusy] = useState(false);

  const writableVaults = vaults.filter((v) => v.status === "unlocked" && !v.is_read_only);

  const visibleSnippets = useMemo(
    () =>
      vaultFilter === "all"
        ? snippets
        : snippets.filter((s) => s.vault_id === vaultFilter),
    [snippets, vaultFilter],
  );

  const reset = () => {
    setEditing(null);
    setVaultId(personalVaultId);
    setName("");
    setDescription("");
    setCommand("");
    setProtocolFilter("ssh");
  };

  const submit = async () => {
    setBusy(true);
    try {
      const proto = protocolFilter || null;
      if (editing) {
        await onUpdate({
          id: editing.id,
          name: name.trim(),
          description: description.trim(),
          command,
          protocol_filter: proto,
          tags: editing.tags,
        });
      } else {
        await onCreate({
          vault_id: vaultId,
          name: name.trim(),
          description: description.trim(),
          command,
          protocol_filter: proto,
          tags: [],
        });
      }
      reset();
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title="Snippets & Commandes rapides"
      subtitle="Chaque snippet est stocké dans son coffre personnel ou partagé"
      maxWidthClass="max-w-3xl"
    >
      <div className="flex flex-col gap-3">
        {vaults.length > 1 && (
          <div className="flex items-center gap-1.5 flex-wrap">
            <button
              type="button"
              onClick={() => setVaultFilter("all")}
              className={`motion-fast px-2.5 py-1 rounded-full text-[11px] font-medium border cursor-pointer ${
                vaultFilter === "all"
                  ? "bg-[var(--accent-soft)] border-[var(--accent-ring)] text-[var(--accent-hover)]"
                  : "border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--lg-card-hover-bg)]"
              }`}
            >
              Tous ({snippets.length})
            </button>
            {vaults.map((v) => {
              const count = snippets.filter((s) => s.vault_id === v.id).length;
              const active = vaultFilter === v.id;
              return (
                <button
                  key={v.id}
                  type="button"
                  onClick={() => setVaultFilter(active ? "all" : v.id)}
                  className={`motion-fast px-2.5 py-1 rounded-full text-[11px] font-medium border inline-flex items-center gap-1 cursor-pointer ${
                    active
                      ? "bg-[var(--accent-soft)] border-[var(--accent-ring)] text-[var(--accent-hover)]"
                      : "border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--lg-card-hover-bg)]"
                  }`}
                >
                  {v.kind === "shared" ? (
                    <Users className="w-3 h-3 opacity-80 shrink-0" />
                  ) : (
                    <User className="w-3 h-3 opacity-80 shrink-0" />
                  )}
                  <span className="truncate max-w-32">{v.name}</span>
                  <span className="font-mono-code text-[10px] opacity-75">{count}</span>
                </button>
              );
            })}
          </div>
        )}

        <div className="grid grid-cols-1 md:grid-cols-5 gap-4">
          <div className="md:col-span-3 flex flex-col gap-2 max-h-96 overflow-y-auto pr-1">
            {visibleSnippets.length === 0 ? (
              <div className="text-xs text-[var(--text-muted)] py-8 text-center">
                Aucun snippet enregistré.
              </div>
            ) : (
              visibleSnippets.map((s) => {
                const v = vaults.find((x) => x.id === s.vault_id);
                return (
                  <div
                    key={s.id}
                    className="rounded-lg bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-3 flex flex-col gap-1.5"
                  >
                    <div className="flex items-center justify-between gap-2">
                      <div className="flex items-center gap-1.5 min-w-0 flex-wrap">
                        <Code2 className="w-3.5 h-3.5 text-[var(--accent-hover)] shrink-0" />
                        <span className="text-xs font-semibold truncate">{s.name}</span>
                        {s.protocol_filter && <ProtocolBadge protocol={s.protocol_filter} compact />}
                        <PillBadge tone={v?.kind === "shared" ? "neutral" : "indigo"}>
                          <span className="inline-flex items-center gap-1 max-w-28" title={v?.name}>
                            {v?.kind === "shared" ? (
                              <Users className="w-2.5 h-2.5 shrink-0 opacity-80" />
                            ) : (
                              <User className="w-2.5 h-2.5 shrink-0 opacity-80" />
                            )}
                            <span className="truncate">{v?.name ?? "Coffre"}</span>
                          </span>
                        </PillBadge>
                      </div>
                      <div className="flex items-center gap-1 shrink-0">
                        <Button
                          size="xs"
                          icon={<Copy className="w-3 h-3" />}
                          onClick={() => onCopyCommand(s.command)}
                        />
                        <Button
                          size="xs"
                          icon={<Edit3 className="w-3 h-3" />}
                          onClick={() => {
                            setEditing(s);
                            setName(s.name);
                            setDescription(s.description);
                            setCommand(s.command);
                            setProtocolFilter(s.protocol_filter ?? "");
                          }}
                        />
                        <Button
                          size="xs"
                          variant="danger"
                          icon={<Trash2 className="w-3 h-3" />}
                          onClick={() => void onDelete(s.id)}
                        />
                      </div>
                    </div>
                    <pre className="font-mono-code text-[11px] bg-[var(--bg-input)] rounded px-2 py-1.5 overflow-x-auto text-[var(--text-secondary)] allow-select">
                      {s.command}
                    </pre>
                  </div>
                );
              })
            )}
          </div>

          <div className="md:col-span-2 rounded-lg bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3 flex flex-col gap-2.5">
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold">
                {editing ? "Modifier le snippet" : "Nouveau snippet"}
              </span>
              {editing && (
                <Button size="xs" variant="ghost" onClick={reset}>
                  Nouveau
                </Button>
              )}
            </div>
            {!editing && (
              <label className="flex flex-col gap-1 text-xs">
                <span className="font-medium text-[var(--text-secondary)]">Coffre</span>
                <select
                  value={vaultId}
                  onChange={(e) => setVaultId(e.target.value)}
                  className="h-8 px-2 rounded-md bg-[var(--bg-surface)] border border-[var(--border-strong)] text-xs"
                >
                  {writableVaults.map((v) => (
                    <option key={v.id} value={v.id}>
                      {v.name}
                    </option>
                  ))}
                </select>
              </label>
            )}
            <Input label="Nom" value={name} onChange={(e) => setName(e.target.value)} />
            <label className="flex flex-col gap-1 text-xs">
              <span className="font-medium text-[var(--text-secondary)]">Protocole</span>
              <select
                value={protocolFilter}
                onChange={(e) => setProtocolFilter(e.target.value as Protocol | "")}
                className="h-8 px-2 rounded-md bg-[var(--bg-surface)] border border-[var(--border-strong)] text-xs"
              >
                <option value="">Tous</option>
                {PROTOCOLS.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.label}
                  </option>
                ))}
              </select>
            </label>
            <Input
              label="Description"
              value={description}
              onChange={(e) => setDescription(e.target.value)}
            />
            <TextArea
              label="Commande"
              rows={4}
              className="font-mono-code text-xs"
              value={command}
              onChange={(e) => setCommand(e.target.value)}
              placeholder="journalctl -u nginx -n 100"
            />
            <Button
              variant="primary"
              disabled={busy || !name.trim() || !command.trim()}
              icon={<Plus className="w-3.5 h-3.5" />}
              onClick={() => void submit()}
            >
              {editing ? "Mettre à jour" : "Ajouter"}
            </Button>
          </div>
        </div>
      </div>
    </Modal>
  );
}
