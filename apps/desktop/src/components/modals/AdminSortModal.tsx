import { useState } from "react";
import { ShieldAlert } from "lucide-react";
import type { FolderSortMode, MergedFolder } from "../../types/models";
import { FOLDER_SORT_MODE_LABELS } from "../../utils/sortNames";
import { Button } from "../ui/Button";
import { Input } from "../ui/Input";
import { Modal } from "../ui/Modal";

export interface PendingAdminSort {
  folder: MergedFolder;
  mode: FolderSortMode;
}

interface AdminSortModalProps {
  pending: PendingAdminSort | null;
  onCancel: () => void;
  onConfirm: (adminPassword: string) => Promise<void>;
}

export function AdminSortModal({ pending, onCancel, onConfirm }: AdminSortModalProps) {
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState(false);

  const handleClose = () => {
    setPassword("");
    onCancel();
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!password.trim() || busy) return;
    setBusy(true);
    try {
      await onConfirm(password);
      setPassword("");
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      open={Boolean(pending)}
      title="Verrou Administrateur requis"
      subtitle={
        pending
          ? `Tri récursif de « ${pending.folder.folder.name} » (${FOLDER_SORT_MODE_LABELS[pending.mode]})`
          : undefined
      }
      onClose={handleClose}
      maxWidthClass="max-w-md"
    >
      <form onSubmit={(e) => void handleSubmit(e)} className="space-y-4">
        <div className="flex items-start gap-2.5 rounded-xl border border-amber-400/25 bg-amber-500/10 px-3 py-2.5 text-xs text-amber-200/95">
          <ShieldAlert className="w-4 h-4 text-amber-300 shrink-0 mt-0.5" />
          <p>
            Ce coffre partagé est protégé par un verrou Administrateur. Saisissez le mot de passe
            Administrateur pour trier ce dossier et ses sous-dossiers.
          </p>
        </div>

        <Input
          label="Mot de passe Administrateur"
          type="password"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          placeholder="••••••••"
          autoFocus
        />

        <div className="flex justify-end gap-2 pt-1">
          <Button type="button" variant="ghost" onClick={handleClose} disabled={busy}>
            Annuler
          </Button>
          <Button type="submit" variant="primary" disabled={!password.trim() || busy}>
            {busy ? "Application..." : "Trier le dossier"}
          </Button>
        </div>
      </form>
    </Modal>
  );
}
