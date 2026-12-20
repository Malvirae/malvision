import { ChevronDown, ChevronRight, Plus } from "lucide-react";
import type { Tag } from "../../types/models";
import { Button } from "../ui/Button";
import { Input, TextArea } from "../ui/Input";
import { ToggleSwitch } from "../ui/ToggleSwitch";

interface ConnectionExtrasSectionProps {
  availableTags: Tag[];
  selectedTags: string[];
  onToggleTag: (id: string) => void;
  newTagName: string;
  onNewTagNameChange: (v: string) => void;
  onCreateTag: () => void;
  wolOpen: boolean;
  onToggleWol: () => void;
  wolHost: string;
  onWolHostChange: (v: string) => void;
  wolMac: string;
  onWolMacChange: (v: string) => void;
  wolPort: string;
  onWolPortChange: (v: string) => void;
  isPriority: boolean;
  onPriorityChange: (v: boolean) => void;
  notes: string;
  onNotesChange: (v: string) => void;
}

export function ConnectionExtrasSection({
  availableTags,
  selectedTags,
  onToggleTag,
  newTagName,
  onNewTagNameChange,
  onCreateTag,
  wolOpen,
  onToggleWol,
  wolHost,
  onWolHostChange,
  wolMac,
  onWolMacChange,
  wolPort,
  onWolPortChange,
  isPriority,
  onPriorityChange,
  notes,
  onNotesChange,
}: ConnectionExtrasSectionProps) {
  return (
    <>
      <div className="flex flex-col gap-1.5">
        <span className="text-xs font-medium text-[var(--text-secondary)]">Tags</span>
        <div className="flex items-center gap-1.5 flex-wrap">
          {availableTags.map((t) => {
            const active = selectedTags.includes(t.id);
            return (
              <button
                key={t.id}
                type="button"
                onClick={() => onToggleTag(t.id)}
                className={`px-2 py-0.5 rounded-full text-[11px] border cursor-pointer ${
                  active
                    ? "bg-[var(--accent-soft)] border-[var(--accent)] text-[var(--accent-hover)]"
                    : "border-[var(--border-subtle)] text-[var(--text-secondary)]"
                }`}
              >
                #{t.name}
              </button>
            );
          })}
          <div className="flex items-center gap-1">
            <input
              value={newTagName}
              onChange={(e) => onNewTagNameChange(e.target.value)}
              placeholder="Nouveau tag…"
              className="h-6 px-2 w-28 rounded bg-[var(--bg-input)] border border-[var(--border-subtle)] text-[11px]"
            />
            <Button
              size="xs"
              type="button"
              disabled={!newTagName.trim()}
              icon={<Plus className="w-3 h-3" />}
              onClick={onCreateTag}
            >
              Tag
            </Button>
          </div>
        </div>
      </div>

      <div className="rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-input)]">
        <button
          type="button"
          onClick={onToggleWol}
          className="w-full px-3 py-2 flex items-center gap-2 text-xs font-medium text-[var(--text-secondary)] cursor-pointer"
        >
          {wolOpen ? (
            <ChevronDown className="w-3.5 h-3.5" />
          ) : (
            <ChevronRight className="w-3.5 h-3.5" />
          )}
          Wake-on-LAN (optionnel)
        </button>
        {wolOpen && (
          <div className="px-3 pb-3 grid grid-cols-3 gap-2">
            <Input
              label="Broadcast / Hôte"
              mono
              value={wolHost}
              onChange={(e) => onWolHostChange(e.target.value)}
              placeholder="192.168.1.255"
            />
            <Input
              label="Adresse MAC"
              mono
              value={wolMac}
              onChange={(e) => onWolMacChange(e.target.value)}
              placeholder="AA:BB:CC:DD:EE:FF"
            />
            <Input
              label="Port UDP"
              type="number"
              mono
              value={wolPort}
              onChange={(e) => onWolPortChange(e.target.value)}
            />
          </div>
        )}
      </div>

      <div className="flex items-center justify-between gap-3 py-1.5 px-3 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-input)]">
        <span className="text-xs text-[var(--text-secondary)]">
          Connexion prioritaire (remontée en tête)
        </span>
        <ToggleSwitch
          checked={isPriority}
          onChange={onPriorityChange}
          ariaLabel="Connexion prioritaire (remontée en tête)"
        />
      </div>

      <TextArea
        label="Notes Markdown"
        rows={3}
        value={notes}
        onChange={(e) => onNotesChange(e.target.value)}
        placeholder="Procédure d'accès, contexte client…"
      />
    </>
  );
}
