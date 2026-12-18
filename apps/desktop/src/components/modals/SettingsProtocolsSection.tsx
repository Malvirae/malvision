import { useState } from "react";
import { FolderOpen, Search, ShieldAlert } from "lucide-react";
import { api, pickExecutableFile } from "../../lib/api";
import type { UiSettings } from "../../types/models";
import { Button } from "../ui/Button";
import { Input } from "../ui/Input";
import { SegmentedControl } from "../ui/SegmentedControl";

interface SettingsProtocolsSectionProps {
  draft: UiSettings;
  onChange: (updater: (prev: UiSettings) => UiSettings) => void;
}

export function SettingsProtocolsSection({
  draft,
  onChange,
}: SettingsProtocolsSectionProps) {
  const [detectHint, setDetectHint] = useState<string | null>(null);

  const handleAutoDetect = async () => {
    const res = await api.detectExternalApps();
    onChange((prev) => ({
      ...prev,
      anydesk_path: res.anydesk_path ?? prev.anydesk_path,
      rustdesk_path: res.rustdesk_path ?? prev.rustdesk_path,
    }));
    const parts = [
      `AnyDesk : ${res.anydesk_path ? "trouvé" : "non trouvé"}`,
      `RustDesk : ${res.rustdesk_path ? "trouvé" : "non trouvé"}`,
    ];
    setDetectHint(parts.join(" · "));
  };

  return (
    <div className="rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3 flex flex-col gap-3">
      <div className="flex items-center justify-between gap-2">
        <span className="text-xs font-semibold text-[var(--text-primary)]">
          Protocoles & Apps externes
        </span>
        <Button
          size="xs"
          variant="secondary"
          icon={<Search className="w-3 h-3" />}
          onClick={() => void handleAutoDetect()}
        >
          Détecter
        </Button>
      </div>

      {detectHint && (
        <div className="text-[11px] text-[var(--accent-hover)]">{detectHint}</div>
      )}

      <div className="flex items-end gap-2">
        <div className="flex-1 min-w-0">
          <Input
            label="Chemin AnyDesk.exe (optionnel)"
            mono
            value={draft.anydesk_path ?? ""}
            placeholder="Détection automatique"
            onChange={(e) =>
              onChange((prev) => ({
                ...prev,
                anydesk_path: e.target.value.trim() || null,
              }))
            }
          />
        </div>
        <Button
          size="sm"
          variant="ghost"
          icon={<FolderOpen className="w-3.5 h-3.5" />}
          onClick={async () => {
            const p = await pickExecutableFile("Sélectionner AnyDesk.exe");
            if (p) onChange((prev) => ({ ...prev, anydesk_path: p }));
          }}
        >
          Parcourir
        </Button>
      </div>

      <div className="flex items-end gap-2">
        <div className="flex-1 min-w-0">
          <Input
            label="Chemin rustdesk.exe (optionnel)"
            mono
            value={draft.rustdesk_path ?? ""}
            placeholder="Détection automatique"
            onChange={(e) =>
              onChange((prev) => ({
                ...prev,
                rustdesk_path: e.target.value.trim() || null,
              }))
            }
          />
        </div>
        <Button
          size="sm"
          variant="ghost"
          icon={<FolderOpen className="w-3.5 h-3.5" />}
          onClick={async () => {
            const p = await pickExecutableFile("Sélectionner rustdesk.exe");
            if (p) onChange((prev) => ({ ...prev, rustdesk_path: p }));
          }}
        >
          Parcourir
        </Button>
      </div>

      <div className="flex flex-col gap-1.5">
        <label className="flex items-center gap-2 text-xs text-[var(--text-secondary)] cursor-pointer">
          <input
            type="checkbox"
            checked={draft.allow_rustdesk_cli_password}
            onChange={(e) =>
              onChange((prev) => ({
                ...prev,
                allow_rustdesk_cli_password: e.target.checked,
              }))
            }
          />
          Autoriser l'injection CLI <code className="font-mono-code">--password</code> pour RustDesk
        </label>
        <div className="pl-5 flex items-start gap-1.5 text-[11px] text-amber-400/90 leading-snug">
          <ShieldAlert className="w-3.5 h-3.5 shrink-0 mt-0.5" />
          <span>
            Déconseillé : expose le mot de passe dans la ligne de commande du processus enfant. Par
            défaut, Malvision le copie dans le presse-papiers avec effacement automatique.
          </span>
        </div>
      </div>

      <div className="flex items-center justify-between gap-2 pt-1 border-t border-[var(--border-subtle)]">
        <span className="text-xs text-[var(--text-secondary)]">Raccourcis Windows RDP par défaut</span>
        <SegmentedControl<"fullscreen_only" | "remote" | "local">
          value={draft.rdp_default_keyboard_hook}
          onChange={(rdp_default_keyboard_hook) =>
            onChange((prev) => ({ ...prev, rdp_default_keyboard_hook }))
          }
          options={[
            { value: "fullscreen_only", label: "Plein écran" },
            { value: "remote", label: "Distant" },
            { value: "local", label: "Local" },
          ]}
        />
      </div>
    </div>
  );
}
