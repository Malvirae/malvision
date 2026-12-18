import { useState } from "react";
import { FolderOpen, Search, ShieldAlert } from "lucide-react";
import { api, pickExecutableFile } from "../../lib/api";
import type { UiSettings } from "../../types/models";
import { Button } from "../ui/Button";
import { SegmentedControl } from "../ui/SegmentedControl";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { SettingsRow } from "./SettingsRow";

interface SettingsProtocolsSectionProps {
  draft: UiSettings;
  onChange: React.Dispatch<React.SetStateAction<UiSettings>>;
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
    setDetectHint(
      `AnyDesk : ${res.anydesk_path ? "trouvé" : "non trouvé"} · RustDesk : ${
        res.rustdesk_path ? "trouvé" : "non trouvé"
      }`,
    );
  };

  return (
    <div className="flex flex-col">
      <div className="flex items-center justify-between gap-2 pb-2">
        <h3 className="text-xs font-semibold uppercase tracking-wider text-[var(--text-muted)]">
          Protocoles &amp; Applications externes
        </h3>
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
        <div className="mb-2 text-[11px] text-[var(--accent-hover)]">{detectHint}</div>
      )}

      <div className="py-3 border-b border-[var(--border-subtle)] flex flex-col gap-1.5">
        <span className="text-xs font-medium text-[var(--text-primary)]">
          Chemin AnyDesk.exe
        </span>
        <div className="flex items-center gap-2">
          <input
            value={draft.anydesk_path ?? ""}
            placeholder="Détection automatique"
            onChange={(e) =>
              onChange((prev) => ({
                ...prev,
                anydesk_path: e.target.value.trim() || null,
              }))
            }
            className="font-mono-code flex-1 min-w-0 h-8 px-3 rounded-xl glass-input text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
          />
          <Button
            size="xs"
            variant="secondary"
            icon={<FolderOpen className="w-3 h-3" />}
            onClick={async () => {
              const p = await pickExecutableFile("Sélectionner AnyDesk.exe");
              if (p) onChange((prev) => ({ ...prev, anydesk_path: p }));
            }}
          >
            Parcourir
          </Button>
        </div>
      </div>

      <div className="py-3 border-b border-[var(--border-subtle)] flex flex-col gap-1.5">
        <span className="text-xs font-medium text-[var(--text-primary)]">
          Chemin rustdesk.exe
        </span>
        <div className="flex items-center gap-2">
          <input
            value={draft.rustdesk_path ?? ""}
            placeholder="Détection automatique"
            onChange={(e) =>
              onChange((prev) => ({
                ...prev,
                rustdesk_path: e.target.value.trim() || null,
              }))
            }
            className="font-mono-code flex-1 min-w-0 h-8 px-3 rounded-xl glass-input text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
          />
          <Button
            size="xs"
            variant="secondary"
            icon={<FolderOpen className="w-3 h-3" />}
            onClick={async () => {
              const p = await pickExecutableFile("Sélectionner rustdesk.exe");
              if (p) onChange((prev) => ({ ...prev, rustdesk_path: p }));
            }}
          >
            Parcourir
          </Button>
        </div>
      </div>

      <div className="py-3 border-b border-[var(--border-subtle)] flex flex-col gap-2">
        <div className="flex items-center justify-between gap-4">
          <div className="min-w-0 flex-1">
            <div className="text-xs font-medium text-[var(--text-primary)]">
              Injection CLI <code className="font-mono-code">--password</code> (RustDesk)
            </div>
            <p className="text-[11px] text-[var(--text-muted)] mt-0.5 leading-snug">
              Opt-in explicite : par défaut, le mot de passe est copié dans le presse-papiers.
            </p>
          </div>
          <ToggleSwitch
            checked={draft.allow_rustdesk_cli_password}
            ariaLabel="Autoriser l'injection CLI --password pour RustDesk"
            onChange={(allow_rustdesk_cli_password) =>
              onChange((prev) => ({ ...prev, allow_rustdesk_cli_password }))
            }
          />
        </div>
        {draft.allow_rustdesk_cli_password && (
          <div className="flex items-start gap-1.5 px-2.5 py-2 rounded-xl bg-amber-500/12 border border-amber-400/30 text-[11px] text-amber-300 leading-snug">
            <ShieldAlert className="w-3.5 h-3.5 shrink-0 mt-0.5" />
            <span>
              Déconseillé : expose temporairement le secret dans la ligne de commande du processus
              enfant.
            </span>
          </div>
        )}
      </div>

      <SettingsRow
        title="Raccourcis clavier Windows RDP"
        description="Automatique selon le focus (recommandé) : envoyés au PC distant quand la session RDP est active, sinon au PC hôte."
      >
        <SegmentedControl<"remote" | "local">
          value={draft.rdp_default_keyboard_hook === "local" ? "local" : "remote"}
          onChange={(rdp_default_keyboard_hook) =>
            onChange((prev) => ({ ...prev, rdp_default_keyboard_hook }))
          }
          options={[
            { value: "remote", label: "Auto (focus)" },
            { value: "local", label: "PC hôte" },
          ]}
        />
      </SettingsRow>
    </div>
  );
}
