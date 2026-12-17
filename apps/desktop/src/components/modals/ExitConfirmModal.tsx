import { AlertTriangle } from "lucide-react";
import { Button } from "../ui/Button";
import { Modal } from "../ui/Modal";

interface ExitConfirmModalProps {
  open: boolean;
  activeSessionCount: number;
  onCancel: () => void;
  onConfirmQuit: () => void;
}

export function ExitConfirmModal({
  open,
  activeSessionCount,
  onCancel,
  onConfirmQuit,
}: ExitConfirmModalProps) {
  return (
    <Modal
      open={open}
      onClose={onCancel}
      title="Quitter Malvision 2.0 ?"
      subtitle="Des onglets de session sont actuellement actifs"
      maxWidthClass="max-w-md"
      footer={
        <>
          <Button variant="ghost" onClick={onCancel}>
            Rester ouvert
          </Button>
          <Button variant="danger" onClick={onConfirmQuit}>
            Quitter Malvision
          </Button>
        </>
      }
    >
      <div className="flex items-start gap-3 text-xs text-[var(--text-secondary)]">
        <div className="w-8 h-8 rounded-lg bg-amber-500/15 border border-amber-500/30 flex items-center justify-center shrink-0">
          <AlertTriangle className="w-4 h-4 text-amber-400" />
        </div>
        <div className="leading-relaxed">
          Vous avez actuellement{" "}
          <strong className="text-[var(--text-primary)]">{activeSessionCount}</strong>{" "}
          {activeSessionCount > 1 ? "sessions ouvertes" : "session ouverte"}. Fermer l'application
          mettra fin à toutes les sessions et verrouillera les coffres en mémoire.
        </div>
      </div>
    </Modal>
  );
}
