import { ArrowRightLeft, CopyPlus, Lock, Save } from "lucide-react";
import type { VaultSummary } from "../../types/models";
import { Button } from "../ui/Button";
import { SegmentedControl } from "../ui/SegmentedControl";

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
        <div className="py-3 border-b border-[var(--border-subtle)] flex flex-col gap-2">
          <span className="text-[10.5px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
            Transfert multi-coffres
          </span>
          <div className="flex flex-col gap-1.5">
            {otherVaults.map((v) => (
              <div key={v.id} className="grid grid-cols-2 gap-1.5">
                <Button
                  size="xs"
                  icon={<CopyPlus className="w-3 h-3 text-indigo-400 shrink-0" />}
                  onClick={() => onDuplicateToVault(connectionId, v.id)}
                  title={`Dupliquer vers « ${v.name} »`}
                  className="min-w-0 justify-start"
                >
                  <span className="truncate">Copier → {v.name}</span>
                </Button>
                <Button
                  size="xs"
                  icon={<ArrowRightLeft className="w-3 h-3 text-sky-400 shrink-0" />}
                  onClick={() => onMoveToVault(connectionId, v.id)}
                  title={`Déplacer vers « ${v.name} »`}
                  className="min-w-0 justify-start"
                >
                  <span className="truncate">Dépl. → {v.name}</span>
                </Button>
              </div>
            ))}
          </div>
        </div>
      )}

      <div className="py-3 flex flex-col gap-2">
        <div className="flex items-center justify-between gap-2 min-w-0">
          <SegmentedControl<"shared" | "personal">
            value={noteTab}
            onChange={onChangeNoteTab}
            size="xs"
            options={[
              { value: "shared", label: "Partagées" },
              {
                value: "personal",
                label: "Perso",
                icon: <Lock className="w-2.5 h-2.5 shrink-0" />,
              },
            ]}
          />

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
          rows={4}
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
          className="motion-fast w-full p-2.5 rounded-lg glass-input focus:outline-none text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)] resize-y"
        />
      </div>
    </>
  );
}
