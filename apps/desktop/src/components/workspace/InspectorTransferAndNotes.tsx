import { ArrowRightLeft, CopyPlus, Lock, Save } from "lucide-react";
import type { VaultSummary } from "../../types/models";
import { Button } from "../ui/Button";

interface InspectorTransferAndNotesProps {
  connectionId: string;
  otherVaults: VaultSummary[];
  noteTab: "shared" | "personal";
  sharedDraft: string;
  personalDraft: string;
  isReadOnlyShared: boolean;
  savingNotes: boolean;
  onChangeNoteTab: (tab: "shared" | "personal") => void;
  onChangeSharedDraft: (val: string) => void;
  onChangePersonalDraft: (val: string) => void;
  onSaveNotes: () => void;
  onDuplicateToVault: (connId: string, targetVaultId: string) => void;
  onMoveToVault: (connId: string, targetVaultId: string) => void;
}

export function InspectorTransferAndNotes({
  connectionId,
  otherVaults,
  noteTab,
  sharedDraft,
  personalDraft,
  isReadOnlyShared,
  savingNotes,
  onChangeNoteTab,
  onChangeSharedDraft,
  onChangePersonalDraft,
  onSaveNotes,
  onDuplicateToVault,
  onMoveToVault,
}: InspectorTransferAndNotesProps) {
  return (
    <>
      {otherVaults.length > 0 && (
        <div className="rounded-lg bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-2.5 flex flex-col gap-2">
          <span className="text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
            Transfert multi-coffres
          </span>
          <div className="flex flex-col gap-1.5">
            {otherVaults.map((v) => (
              <div key={v.id} className="grid grid-cols-1 gap-1">
                <Button
                  size="xs"
                  icon={<CopyPlus className="w-3 h-3 text-indigo-400 shrink-0" />}
                  onClick={() => onDuplicateToVault(connectionId, v.id)}
                  title={`Dupliquer vers « ${v.name} »`}
                  className="w-full min-w-0 justify-start"
                >
                  <span className="truncate">Dupliquer → {v.name}</span>
                </Button>
                <Button
                  size="xs"
                  icon={<ArrowRightLeft className="w-3 h-3 text-sky-400 shrink-0" />}
                  onClick={() => onMoveToVault(connectionId, v.id)}
                  title={`Déplacer vers « ${v.name} »`}
                  className="w-full min-w-0 justify-start"
                >
                  <span className="truncate">Déplacer → {v.name}</span>
                </Button>
              </div>
            ))}
          </div>
        </div>
      )}

      <div className="flex flex-col gap-2">
        <div className="flex items-center justify-between gap-2 min-w-0">
          <div className="inline-flex items-center rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] p-0.5 text-[11px] min-w-0 shrink-0">
            <button
              type="button"
              onClick={() => onChangeNoteTab("shared")}
              className={`px-2 py-0.5 rounded cursor-pointer whitespace-nowrap shrink-0 ${
                noteTab === "shared"
                  ? "bg-[var(--bg-surface-hover)] text-[var(--text-primary)] font-medium"
                  : "text-[var(--text-secondary)]"
              }`}
            >
              Partagées
            </button>
            <button
              type="button"
              onClick={() => onChangeNoteTab("personal")}
              className={`px-2 py-0.5 rounded cursor-pointer whitespace-nowrap shrink-0 inline-flex items-center gap-1 ${
                noteTab === "personal"
                  ? "bg-[var(--bg-surface-hover)] text-[var(--text-primary)] font-medium"
                  : "text-[var(--text-secondary)]"
              }`}
            >
              <Lock className="w-2.5 h-2.5 shrink-0" />
              <span>Perso</span>
            </button>
          </div>

          <Button
            size="xs"
            variant="ghost"
            disabled={savingNotes || (noteTab === "shared" && isReadOnlyShared)}
            icon={<Save className="w-3 h-3 shrink-0" />}
            onClick={onSaveNotes}
            className="shrink-0"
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
              ? onChangePersonalDraft(e.target.value)
              : onChangeSharedDraft(e.target.value)
          }
          placeholder={
            noteTab === "personal"
              ? "Notes privées (stockées uniquement dans votre coffre personnel)…"
              : "Notes techniques partagées…"
          }
          className="w-full p-2.5 rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] focus:border-[var(--accent)] focus:outline-none text-xs text-[var(--text-primary)] resize-y"
        />
      </div>
    </>
  );
}
