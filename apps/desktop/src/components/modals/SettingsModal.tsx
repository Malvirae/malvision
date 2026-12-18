import { useEffect, useRef, useState } from "react";
import type { UiDensity, UiSettings, UiThemeMode } from "../../types/models";
import { Button } from "../ui/Button";
import { Input } from "../ui/Input";
import { Modal } from "../ui/Modal";
import { SegmentedControl } from "../ui/SegmentedControl";
import { SettingsNetworkSection } from "./SettingsNetworkSection";
import { SettingsProtocolsSection } from "./SettingsProtocolsSection";

interface SettingsModalProps {
  open: boolean;
  settings: UiSettings;
  dataDir: string;
  onClose: () => void;
  onSave: (next: UiSettings) => Promise<void>;
}

function resolveThemeMode(mode: UiThemeMode): "dark" | "light" {
  if (mode === "system") {
    return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  }
  return mode;
}

export function SettingsModal({
  open,
  settings,
  dataDir,
  onClose,
  onSave,
}: SettingsModalProps) {
  const [draft, setDraft] = useState<UiSettings>(settings);
  const [busy, setBusy] = useState(false);
  const wasOpenRef = useRef(false);

  useEffect(() => {
    if (open && !wasOpenRef.current) {
      setDraft(settings);
    }
    wasOpenRef.current = open;
  }, [open, settings]);

  useEffect(() => {
    if (!open) return;
    document.documentElement.setAttribute("data-theme", resolveThemeMode(draft.theme_mode));
    document.documentElement.setAttribute("data-density", draft.density);
  }, [open, draft.theme_mode, draft.density]);

  const handleCancel = () => {
    document.documentElement.setAttribute("data-theme", resolveThemeMode(settings.theme_mode));
    document.documentElement.setAttribute("data-density", settings.density);
    onClose();
  };

  const handleSave = async () => {
    setBusy(true);
    try {
      await onSave(draft);
      onClose();
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      open={open}
      onClose={handleCancel}
      title="Paramètres de Malvision 2.0"
      subtitle="Préférences locales enregistrées dans ui_settings.json"
      maxWidthClass="max-w-lg"
      footer={
        <>
          <Button variant="ghost" onClick={handleCancel}>
            Annuler
          </Button>
          <Button variant="primary" disabled={busy} onClick={() => void handleSave()}>
            Enregistrer
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <div className="flex items-center justify-between gap-3">
          <span className="text-xs font-medium text-[var(--text-secondary)]">Thème d'interface</span>
          <SegmentedControl<UiThemeMode>
            value={draft.theme_mode}
            onChange={(theme_mode) => setDraft((prev) => ({ ...prev, theme_mode }))}
            options={[
              { value: "dark", label: "Obsidian" },
              { value: "light", label: "Clair" },
              { value: "system", label: "Système" },
            ]}
          />
        </div>

        <div className="flex items-center justify-between gap-3">
          <span className="text-xs font-medium text-[var(--text-secondary)]">Densité</span>
          <SegmentedControl<UiDensity>
            value={draft.density}
            onChange={(density) => setDraft((prev) => ({ ...prev, density }))}
            options={[
              { value: "comfortable", label: "Confort" },
              { value: "compact", label: "Cockpit" },
            ]}
          />
        </div>

        <Input
          label="Effacement automatique du presse-papiers (secondes)"
          type="number"
          mono
          min={5}
          max={300}
          value={draft.clipboard_clear_secs}
          onChange={(e) =>
            setDraft((prev) => ({
              ...prev,
              clipboard_clear_secs: Math.max(5, Math.min(300, Number(e.target.value) || 20)),
            }))
          }
        />

        <label className="flex items-center gap-2 text-xs text-[var(--text-secondary)] cursor-pointer">
          <input
            type="checkbox"
            checked={draft.confirm_exit_active_sessions}
            onChange={(e) =>
              setDraft((prev) => ({ ...prev, confirm_exit_active_sessions: e.target.checked }))
            }
          />
          Demander confirmation avant de quitter si des sessions sont ouvertes
        </label>

        <label className="flex items-center gap-2 text-xs text-[var(--text-secondary)] cursor-pointer">
          <input
            type="checkbox"
            checked={draft.close_to_tray}
            onChange={(e) => setDraft((prev) => ({ ...prev, close_to_tray: e.target.checked }))}
          />
          Fermer dans la zone de notification (tray)
        </label>

        <label
          className={`flex items-center gap-2 pl-5 text-xs cursor-pointer ${
            draft.close_to_tray
              ? "text-[var(--text-secondary)]"
              : "text-[var(--text-muted)] opacity-60 cursor-not-allowed"
          }`}
        >
          <input
            type="checkbox"
            disabled={!draft.close_to_tray}
            checked={draft.lock_on_tray_minimize}
            onChange={(e) =>
              setDraft((prev) => ({ ...prev, lock_on_tray_minimize: e.target.checked }))
            }
          />
          Verrouiller automatiquement les coffres lors de la réduction dans le tray
        </label>

        <label className="flex items-center gap-2 text-xs text-[var(--text-secondary)] cursor-pointer">
          <input
            type="checkbox"
            checked={draft.start_minimized}
            onChange={(e) => setDraft((prev) => ({ ...prev, start_minimized: e.target.checked }))}
          />
          Démarrer réduit dans la zone de notification
        </label>

        <SettingsNetworkSection draft={draft} onChange={setDraft} />

        <SettingsProtocolsSection draft={draft} onChange={setDraft} />

        <div className="rounded-lg bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3 text-[11px]">
          <div className="text-[var(--text-muted)]">Répertoire local v2 (isolé de la v1)</div>
          <div className="font-mono-code text-[var(--text-primary)] mt-1 break-all allow-select">
            {dataDir}
          </div>
        </div>
      </div>
    </Modal>
  );
}
