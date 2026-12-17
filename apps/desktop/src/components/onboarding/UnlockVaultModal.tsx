import { useEffect, useState } from "react";
import { LockOpen } from "lucide-react";
import type { VaultSummary } from "../../types/models";
import { Button } from "../ui/Button";
import { Input } from "../ui/Input";
import { Modal } from "../ui/Modal";

interface UnlockVaultModalProps {
  vault: VaultSummary | null;
  onClose: () => void;
  onUnlock: (vaultId: string, password: string, rememberOnPc: boolean) => Promise<void>;
}

export function UnlockVaultModal({ vault, onClose, onUnlock }: UnlockVaultModalProps) {
  const [password, setPassword] = useState("");
  const [remember, setRemember] = useState(vault?.remember_on_this_pc ?? true);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (vault) {
      setPassword("");
      setRemember(vault.remember_on_this_pc);
    }
  }, [vault]);

  if (!vault) return null;

  const submit = async () => {
    setBusy(true);
    try {
      await onUnlock(vault.id, password, remember);
      setPassword("");
      onClose();
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      open={Boolean(vault)}
      onClose={onClose}
      title={`Déverrouiller « ${vault.name} »`}
      subtitle={vault.path}
      maxWidthClass="max-w-md"
      footer={
        <>
          <Button variant="ghost" onClick={onClose}>
            Annuler
          </Button>
          <Button
            variant="primary"
            disabled={busy || !password}
            icon={<LockOpen className="w-3.5 h-3.5" />}
            onClick={() => void submit()}
          >
            Déverrouiller
          </Button>
        </>
      }
    >
      <form
        className="flex flex-col gap-3"
        onSubmit={(e) => {
          e.preventDefault();
          void submit();
        }}
      >
        <Input
          label="Mot de passe maître"
          type="password"
          autoFocus
          value={password}
          onChange={(e) => setPassword(e.target.value)}
        />
        <label className="flex items-center gap-2 text-xs text-[var(--text-secondary)] cursor-pointer">
          <input
            type="checkbox"
            checked={remember}
            onChange={(e) => setRemember(e.target.checked)}
          />
          Se souvenir sur ce PC (scellement DPAPI local)
        </label>
      </form>
    </Modal>
  );
}
