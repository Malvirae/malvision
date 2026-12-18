import type { UiSettings } from "../../types/models";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { SettingsRow } from "./SettingsRow";

interface SettingsNetworkSectionProps {
  draft: UiSettings;
  onChange: React.Dispatch<React.SetStateAction<UiSettings>>;
}

export function SettingsNetworkSection({ draft, onChange }: SettingsNetworkSectionProps) {
  return (
    <div className="flex flex-col">
      <h3 className="text-xs font-semibold uppercase tracking-wider text-[var(--text-muted)] pb-2">
        Surveillance réseau &amp; Sondes UP/DOWN
      </h3>

      <SettingsRow
        title="Sonder automatiquement en arrière-plan"
        description="Vérifie périodiquement la joignabilité TCP de vos hôtes et affiche les pastilles UP/DOWN."
      >
        <ToggleSwitch
          checked={draft.enable_status_probes}
          ariaLabel="Sonder automatiquement en arrière-plan"
          onChange={(enable_status_probes) =>
            onChange((prev) => ({ ...prev, enable_status_probes }))
          }
        />
      </SettingsRow>

      <SettingsRow
        title="Intervalle de scan"
        description="Fréquence des vérifications TCP automatiques."
        disabled={!draft.enable_status_probes}
      >
        <select
          disabled={!draft.enable_status_probes}
          value={draft.status_probe_interval_secs}
          onChange={(e) =>
            onChange((prev) => ({
              ...prev,
              status_probe_interval_secs: Number(e.target.value) || 60,
            }))
          }
          className="h-8 px-2.5 rounded-xl glass-input text-xs text-[var(--text-primary)] focus:outline-none disabled:opacity-50"
        >
          <option value={30}>Toutes les 30 s</option>
          <option value={60}>Toutes les 60 s</option>
          <option value={120}>Toutes les 2 min</option>
          <option value={300}>Toutes les 5 min</option>
        </select>
      </SettingsRow>

      <SettingsRow
        title="Timeout sonde TCP"
        description="Délai maximal d'attente par hôte avant de le marquer hors ligne."
        disabled={!draft.enable_status_probes}
      >
        <div className="flex items-center gap-1.5">
          <input
            type="number"
            min={500}
            max={5000}
            disabled={!draft.enable_status_probes}
            value={draft.status_probe_timeout_ms}
            onChange={(e) =>
              onChange((prev) => ({
                ...prev,
                status_probe_timeout_ms: Math.max(
                  500,
                  Math.min(5000, Number(e.target.value) || 1800),
                ),
              }))
            }
            className="font-mono-code w-24 h-8 px-2.5 rounded-xl glass-input text-xs text-right text-[var(--text-primary)] focus:outline-none disabled:opacity-50"
          />
          <span className="text-[11px] text-[var(--text-muted)]">ms</span>
        </div>
      </SettingsRow>
    </div>
  );
}
