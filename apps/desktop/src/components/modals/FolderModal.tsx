import { useEffect, useState } from "react";
import { Lock, Users } from "lucide-react";
import type { MergedFolder, VaultSummary } from "../../types/models";
import type { CreateFolderRequest, UpdateFolderRequest } from "../../types/requests";
import { compareFolders } from "../../utils/sortNames";
import { Button } from "../ui/Button";
import { Input, TextArea } from "../ui/Input";
import { Modal } from "../ui/Modal";

interface FolderModalProps {
  open: boolean;
  editing: MergedFolder | null;
  initialParentId: string | null;
  initialVaultId: string | null;
  personalVaultId: string;
  vaults: VaultSummary[];
  folders: MergedFolder[];
  onClose: () => void;
  onCreate: (req: CreateFolderRequest) => Promise<void>;
  onUpdate: (req: UpdateFolderRequest) => Promise<void>;
  onError?: (message: string) => void;
}

export function FolderModal({
  open,
  editing,
  initialParentId,
  initialVaultId,
  personalVaultId,
  vaults,
  folders,
  onClose,
  onCreate,
  onUpdate,
  onError,
}: FolderModalProps) {
  const sharedVault = vaults.find((v) => v.kind === "shared" && v.status === "unlocked" && !v.is_read_only);
  const personalVault = vaults.find(
    (v) => v.id === personalVaultId && v.kind === "personal" && v.status === "unlocked" && !v.is_read_only,
  );
  const hasPersonalVault = Boolean(personalVault);
  const [vaultId, setVaultId] = useState(personalVaultId);
  const [parentId, setParentId] = useState<string | null>(null);
  const [name, setName] = useState("");
  const [notes, setNotes] = useState("");
  const [sortOrder, setSortOrder] = useState("0");
  const [busy, setBusy] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  useEffect(() => {
    if (!open) {
      setErrorMsg(null);
      return;
    }
    setErrorMsg(null);
    if (editing) {
      setVaultId(editing.source_vault_id);
      setParentId(editing.folder.parent_id);
      setName(editing.folder.name);
      setNotes(editing.folder.notes_markdown);
      setSortOrder(String(editing.folder.sort_order));
    } else {
      setVaultId(initialVaultId ?? (sharedVault ? sharedVault.id : personalVaultId));
      setParentId(initialParentId);
      setName("");
      setNotes("");
      setSortOrder("0");
    }
  }, [open, editing, initialParentId, initialVaultId, personalVaultId, sharedVault]);

  const submit = async () => {
    setBusy(true);
    setErrorMsg(null);
    try {
      const order = Number(sortOrder) || 0;
      if (editing) {
        await onUpdate({
          id: editing.folder.id,
          parent_id: parentId,
          name: name.trim(),
          icon: editing.folder.icon,
          color: editing.folder.color,
          notes_markdown: notes,
          sort_order: order,
        });
      } else {
        await onCreate({
          vault_id: vaultId,
          parent_id: parentId,
          name: name.trim(),
          icon: null,
          color: null,
          notes_markdown: notes,
          sort_order: order,
        });
      }
      onClose();
    } catch (err) {
      const msg = String(err);
      setErrorMsg(msg);
      onError?.(msg);
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title={editing ? `Modifier dossier « ${editing.folder.name} »` : "Nouveau dossier"}
      maxWidthClass="max-w-md"
      footer={
        <>
          <Button variant="ghost" onClick={onClose}>
            Annuler
          </Button>
          <Button variant="primary" disabled={busy || !name.trim()} onClick={() => void submit()}>
            {editing ? "Enregistrer" : "Créer"}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-3">
        {errorMsg && (
          <div className="rounded-lg border border-rose-500/40 bg-rose-500/12 px-3 py-2 text-xs text-rose-300">
            {errorMsg}
          </div>
        )}
        {!editing && sharedVault && hasPersonalVault && (
          <div className="flex items-center justify-between rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-input)] p-2">
            <span className="text-xs text-[var(--text-secondary)]">Coffre cible</span>
            <div className="inline-flex gap-1">
              <button
                type="button"
                onClick={() => setVaultId(sharedVault.id)}
                className={`inline-flex items-center gap-1 px-2 py-1 rounded text-xs cursor-pointer ${
                  vaultId === sharedVault.id
                    ? "bg-[var(--accent)] text-white"
                    : "text-[var(--text-secondary)]"
                }`}
              >
                <Users className="w-3 h-3 shrink-0" />
                <span className="truncate max-w-28">{sharedVault.name}</span>
              </button>
              <button
                type="button"
                onClick={() => setVaultId(personalVaultId)}
                className={`inline-flex items-center gap-1 px-2 py-1 rounded text-xs cursor-pointer ${
                  vaultId === personalVaultId
                    ? "bg-indigo-500/20 text-indigo-300 border border-indigo-500/40"
                    : "text-[var(--text-secondary)]"
                }`}
              >
                <Lock className="w-3 h-3 shrink-0" />
                <span className="truncate max-w-28">{personalVault?.name ?? "Perso"}</span>
              </button>
            </div>
          </div>
        )}

        <Input label="Nom du dossier" value={name} onChange={(e) => setName(e.target.value)} autoFocus />

        <label className="flex flex-col gap-1 text-xs">
          <span className="font-medium text-[var(--text-secondary)]">Dossier parent</span>
          <select
            value={parentId ?? ""}
            onChange={(e) => setParentId(e.target.value || null)}
            className="h-8 px-2.5 rounded-md bg-[var(--bg-input)] border border-[var(--border-strong)] text-xs text-[var(--text-primary)]"
          >
            <option value="">Racine</option>
            {folders
              .filter((f) => f.folder.id !== editing?.folder.id)
              .slice()
              .sort(compareFolders)
              .map((f) => (
                <option key={f.folder.id} value={f.folder.id}>
                  {f.folder.name} ({f.vault_name || (f.source_vault_kind === "shared" ? "Partagé" : "Perso")})
                </option>
              ))}
          </select>
        </label>

        <Input
          label="Ordre d'affichage"
          type="number"
          mono
          value={sortOrder}
          onChange={(e) => setSortOrder(e.target.value)}
        />

        <TextArea
          label="Notes"
          rows={3}
          value={notes}
          onChange={(e) => setNotes(e.target.value)}
        />
      </div>
    </Modal>
  );
}
