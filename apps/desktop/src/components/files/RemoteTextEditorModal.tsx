import { useEffect, useState } from "react";
import { Save, X } from "lucide-react";
import { Button } from "../ui/Button";

interface RemoteTextEditorModalProps {
  open: boolean;
  remotePath: string;
  initialContent: string;
  onClose: () => void;
  onSave: (remotePath: string, content: string) => Promise<void>;
}

export function RemoteTextEditorModal({
  open,
  remotePath,
  initialContent,
  onClose,
  onSave,
}: RemoteTextEditorModalProps) {
  const [content, setContent] = useState(initialContent);
  const [saving, setSaving] = useState(false);
  const [cursor, setCursor] = useState({ line: 1, col: 1 });

  useEffect(() => {
    if (open) {
      setContent(initialContent);
      setCursor({ line: 1, col: 1 });
    }
  }, [open, initialContent, remotePath]);

  const dirty = content !== initialContent;

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        if (!saving) {
          void handleSave();
        }
      } else if (e.key === "Escape") {
        e.preventDefault();
        if (!dirty || window.confirm("Fermer sans enregistrer les modifications ?")) {
          onClose();
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, saving, content, dirty, remotePath]);

  if (!open) return null;

  const handleSave = async () => {
    setSaving(true);
    try {
      await onSave(remotePath, content);
      onClose();
    } finally {
      setSaving(false);
    }
  };

  const updateCursor = (el: HTMLTextAreaElement) => {
    const pos = el.selectionStart ?? 0;
    const before = el.value.slice(0, pos);
    const lines = before.split("\n");
    setCursor({
      line: lines.length,
      col: (lines[lines.length - 1]?.length ?? 0) + 1,
    });
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/65 backdrop-blur-[2px] p-4">
      <div
        className="animate-modal-in w-full max-w-4xl h-[80vh] rounded-xl bg-[var(--bg-elevated)] border border-[var(--border-strong)] flex flex-col overflow-hidden"
        style={{ boxShadow: "var(--shadow-popover)" }}
      >
        <div className="h-11 px-4 border-b border-[var(--border-subtle)] flex items-center justify-between gap-3 bg-[var(--bg-sidebar)]">
          <div className="flex items-center gap-2 min-w-0">
            <span className="font-mono-code text-xs font-medium text-[var(--text-primary)] truncate">
              {remotePath}
            </span>
            {dirty && (
              <span className="px-1.5 py-0.5 rounded bg-amber-500/15 text-amber-400 text-[10px] font-medium">
                Modifié
              </span>
            )}
          </div>
          <div className="flex items-center gap-2 shrink-0">
            <Button
              size="xs"
              variant="primary"
              disabled={saving}
              icon={<Save className="w-3.5 h-3.5" />}
              onClick={() => void handleSave()}
            >
              {saving ? "Enregistrement…" : "Enregistrer (Ctrl+S)"}
            </Button>
            <button
              type="button"
              onClick={() => {
                if (!dirty || window.confirm("Fermer sans enregistrer les modifications ?")) {
                  onClose();
                }
              }}
              className="h-7 w-7 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        <textarea
          value={content}
          onChange={(e) => {
            setContent(e.target.value);
            updateCursor(e.currentTarget);
          }}
          onClick={(e) => updateCursor(e.currentTarget)}
          onKeyUp={(e) => updateCursor(e.currentTarget)}
          spellCheck={false}
          className="flex-1 w-full p-4 bg-[var(--bg-app)] text-[var(--text-primary)] font-mono-code text-xs leading-5 resize-none focus:outline-none"
        />

        <div className="h-7 px-4 border-t border-[var(--border-subtle)] bg-[var(--bg-sidebar)] flex items-center justify-between text-[11px] text-[var(--text-muted)]">
          <span>UTF-8 · Éditeur distant Malvision</span>
          <span className="font-mono-code">
            Ln {cursor.line}, Col {cursor.col}
          </span>
        </div>
      </div>
    </div>
  );
}
