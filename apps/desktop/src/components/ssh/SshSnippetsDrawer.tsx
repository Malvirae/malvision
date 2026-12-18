import { useMemo, useState } from "react";
import { ClipboardPaste, Code2, Play, Plus, Search, User, Users, X } from "lucide-react";
import type { Snippet, VaultSummary } from "../../types/models";
import { PillBadge } from "../ui/Badge";
import { Button } from "../ui/Button";

interface SshSnippetsDrawerProps {
  snippets: Snippet[];
  vaults: VaultSummary[];
  personalVaultId?: string;
  onRunCommand: (command: string) => void;
  onPasteCommand: (command: string) => void;
  onCreateSnippet?: (vaultId: string, name: string, command: string) => Promise<void>;
  onClose: () => void;
}

export function SshSnippetsDrawer({
  snippets,
  vaults,
  personalVaultId,
  onRunCommand,
  onPasteCommand,
  onCreateSnippet,
  onClose,
}: SshSnippetsDrawerProps) {
  const writableVaults = useMemo(
    () => vaults.filter((v) => v.status === "unlocked" && !v.is_read_only),
    [vaults],
  );
  const [query, setQuery] = useState("");
  const [adding, setAdding] = useState(false);
  const [targetVaultId, setTargetVaultId] = useState(
    personalVaultId ?? writableVaults[0]?.id ?? "",
  );
  const [newName, setNewName] = useState("");
  const [newCmd, setNewCmd] = useState("");
  const [saving, setSaving] = useState(false);

  const compatible = useMemo(() => {
    const q = query.trim().toLowerCase();
    return snippets
      .filter((s) => s.protocol_filter === null || s.protocol_filter === "ssh")
      .filter((s) => {
        if (!q) return true;
        return (
          s.name.toLowerCase().includes(q) ||
          s.command.toLowerCase().includes(q) ||
          s.description.toLowerCase().includes(q)
        );
      });
  }, [query, snippets]);

  const handleCreate = async () => {
    const chosenVault = targetVaultId || personalVaultId || writableVaults[0]?.id;
    if (!onCreateSnippet || !chosenVault || !newName.trim() || !newCmd.trim()) return;
    setSaving(true);
    try {
      await onCreateSnippet(chosenVault, newName.trim(), newCmd);
      setNewName("");
      setNewCmd("");
      setAdding(false);
    } finally {
      setSaving(false);
    }
  };

  return (
    <aside className="w-72 shrink-0 border-l border-[var(--border-subtle)] bg-[var(--bg-sidebar)] p-3 flex flex-col gap-2.5">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
          <Code2 className="w-3.5 h-3.5 text-emerald-400" />
          Snippets SSH
        </div>
        <div className="flex items-center gap-1">
          {onCreateSnippet && writableVaults.length > 0 && (
            <Button
              size="xs"
              variant="ghost"
              icon={<Plus className="w-3 h-3" />}
              onClick={() => setAdding((v) => !v)}
              title="Créer un snippet rapide"
            />
          )}
          <button
            type="button"
            onClick={onClose}
            className="p-1 rounded text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      {adding && (
        <div className="rounded-lg bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-2.5 flex flex-col gap-2">
          <select
            value={targetVaultId || personalVaultId || writableVaults[0]?.id || ""}
            onChange={(e) => setTargetVaultId(e.target.value)}
            title="Coffre d'enregistrement du snippet"
            className="w-full h-7 px-2 rounded bg-[var(--bg-input)] border border-[var(--border-subtle)] text-xs text-[var(--text-primary)] focus:border-[var(--accent)] focus:outline-none"
          >
            {writableVaults.map((v) => (
              <option key={v.id} value={v.id}>
                {v.name}
              </option>
            ))}
          </select>
          <input
            value={newName}
            onChange={(e) => setNewName(e.target.value)}
            placeholder="Nom du snippet…"
            className="w-full h-7 px-2 rounded bg-[var(--bg-input)] border border-[var(--border-subtle)] text-xs text-[var(--text-primary)] focus:border-[var(--accent)] focus:outline-none"
          />
          <textarea
            rows={2}
            value={newCmd}
            onChange={(e) => setNewCmd(e.target.value)}
            placeholder="Commande shell…"
            className="w-full p-2 rounded bg-[var(--bg-input)] border border-[var(--border-subtle)] font-mono-code text-[11px] text-[var(--text-primary)] focus:border-[var(--accent)] focus:outline-none resize-none"
          />
          <div className="flex justify-end gap-1.5">
            <Button size="xs" variant="ghost" onClick={() => setAdding(false)}>
              Annuler
            </Button>
            <Button
              size="xs"
              variant="primary"
              disabled={saving || !newName.trim() || !newCmd.trim()}
              onClick={() => void handleCreate()}
            >
              Ajouter
            </Button>
          </div>
        </div>
      )}

      <div className="relative">
        <Search className="w-3.5 h-3.5 text-[var(--text-muted)] absolute left-2 top-2" />
        <input
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Rechercher un snippet…"
          className="w-full h-7 pl-7 pr-2 rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:border-[var(--accent)] focus:outline-none"
        />
      </div>

      <div className="flex-1 min-h-0 overflow-y-auto flex flex-col gap-2 pr-0.5">
        {compatible.length === 0 ? (
          <div className="text-xs text-[var(--text-muted)] text-center py-6">
            Aucun snippet SSH compatible.
          </div>
        ) : (
          compatible.map((s) => {
            const v = vaults.find((x) => x.id === s.vault_id);
            return (
              <div
                key={s.id}
                className="rounded-lg bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-2.5 flex flex-col gap-1.5"
              >
                <div className="flex items-center justify-between gap-1.5">
                  <span className="text-xs font-medium text-[var(--text-primary)] truncate">
                    {s.name}
                  </span>
                  <PillBadge tone={v?.kind === "shared" ? "neutral" : "indigo"}>
                    <span className="inline-flex items-center gap-1 max-w-20" title={v?.name}>
                      {v?.kind === "shared" ? (
                        <Users className="w-2.5 h-2.5 shrink-0 opacity-80" />
                      ) : (
                        <User className="w-2.5 h-2.5 shrink-0 opacity-80" />
                      )}
                      <span className="truncate">{v?.name ?? "Coffre"}</span>
                    </span>
                  </PillBadge>
                </div>
                {s.description && (
                  <div className="text-[11px] text-[var(--text-muted)] line-clamp-2">
                    {s.description}
                  </div>
                )}
                <pre className="font-mono-code text-[11px] text-[var(--text-secondary)] bg-[var(--bg-input)] rounded px-2 py-1 overflow-x-auto whitespace-pre-wrap break-all">
                  {s.command}
                </pre>
                <div className="flex items-center gap-1.5 pt-0.5">
                  <Button
                    size="xs"
                    variant="primary"
                    icon={<Play className="w-3 h-3 shrink-0" />}
                    onClick={() => onRunCommand(s.command)}
                    className="flex-1"
                  >
                    Exécuter
                  </Button>
                  <Button
                    size="xs"
                    variant="secondary"
                    icon={<ClipboardPaste className="w-3 h-3 shrink-0" />}
                    onClick={() => onPasteCommand(s.command)}
                    className="flex-1"
                  >
                    Coller
                  </Button>
                </div>
              </div>
            );
          })
        )}
      </div>
    </aside>
  );
}
