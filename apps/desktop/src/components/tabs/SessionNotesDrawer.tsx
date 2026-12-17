import { Save } from "lucide-react";
import { Button } from "../ui/Button";

interface SessionNotesDrawerProps {
  noteTab: "personal" | "shared";
  personalDraft: string;
  sharedDraft: string;
  isReadOnlyShared: boolean;
  savingNotes: boolean;
  onChangeTab: (tab: "personal" | "shared") => void;
  onChangePersonal: (val: string) => void;
  onChangeShared: (val: string) => void;
  onSave: () => void;
}

export function SessionNotesDrawer({
  noteTab,
  personalDraft,
  sharedDraft,
  isReadOnlyShared,
  savingNotes,
  onChangeTab,
  onChangePersonal,
  onChangeShared,
  onSave,
}: SessionNotesDrawerProps) {
  return (
    <aside className="w-64 shrink-0 border-l border-[var(--border-subtle)] bg-[var(--bg-sidebar)] p-3 flex flex-col gap-2.5">
      <div className="flex items-center justify-between gap-2">
        <span className="text-[11px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
          Notes rapides
        </span>
        <Button
          size="xs"
          variant="ghost"
          disabled={savingNotes || (noteTab === "shared" && isReadOnlyShared)}
          icon={<Save className="w-3 h-3 shrink-0" />}
          onClick={onSave}
        >
          Enregistrer
        </Button>
      </div>
      <div className="inline-flex rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] p-0.5 text-[11px]">
        <button
          type="button"
          onClick={() => onChangeTab("personal")}
          className={`flex-1 px-2 py-0.5 rounded cursor-pointer whitespace-nowrap ${
            noteTab === "personal"
              ? "bg-[var(--bg-surface-hover)] text-[var(--text-primary)] font-medium"
              : "text-[var(--text-secondary)]"
          }`}
        >
          Perso
        </button>
        <button
          type="button"
          onClick={() => onChangeTab("shared")}
          className={`flex-1 px-2 py-0.5 rounded cursor-pointer whitespace-nowrap ${
            noteTab === "shared"
              ? "bg-[var(--bg-surface-hover)] text-[var(--text-primary)] font-medium"
              : "text-[var(--text-secondary)]"
          }`}
        >
          Partagées
        </button>
      </div>
      <textarea
        readOnly={noteTab === "shared" && isReadOnlyShared}
        value={noteTab === "personal" ? personalDraft : sharedDraft}
        onChange={(e) =>
          noteTab === "personal" ? onChangePersonal(e.target.value) : onChangeShared(e.target.value)
        }
        className="flex-1 min-h-0 w-full p-2 rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] focus:border-[var(--accent)] focus:outline-none text-xs text-[var(--text-primary)] resize-none"
      />
    </aside>
  );
}
