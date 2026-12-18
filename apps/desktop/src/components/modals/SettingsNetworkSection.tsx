import type { UiSettings } from "../../types/models";
import { Input } from "../ui/Input";

interface SettingsNetworkSectionProps {
  draft: UiSettings;
  onChange: React.Dispatch<React.SetStateAction<UiSettings>>;
}

export function SettingsNetworkSection({ draft, onChange }: SettingsNetworkSectionProps) {
  return (
    <div className="rounded-lg bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3 flex flex-col gap-3">
      <div className="text-[11px] font-semibold uppercase tracking-wider text-[var(--text-secondary)]">
        Surveillance réseau &amp; Sondes UP/DOWN
      </div>

      <label className="flex items-center gap-2 text-xs text-[var(--text-secondary)] cursor-pointer">
        <input
          type="checkbox"
          checked={draft.enable_status_probes}
          onChange={(e) =>
            onChange((prev) => ({ ...prev, enable_status_probes: e.target.checked }))
          }
        />
        Sonder automatiquement le statut UP/DOWN des connexions en arrière-plan
      </label>

      <div className="grid grid-cols-2 gap-3">
        <label className="flex flex-col gap-1 text-xs">
          <span className="font-medium text-[var(--text-secondary)]">Intervalle de scan</span>
          <select
            disabled={!draft.enable_status_probes}
            value={draft.status_probe_interval_secs}
            onChange={(e) =>
              onChange((prev) => ({
                ...prev,
                status_probe_interval_secs: Number(e.target.value) || 60,
              }))
            }
            className="h-8 px-2 rounded-md bg-[var(--bg-surface)] border border-[var(--border-subtle)] text-xs text-[var(--text-primary)] disabled:opacity-50"
          >
            <option value={30}>Toutes les 30 s</option>
            <option value={60}>Toutes les 60 s</option>
            <option value={120}>Toutes les 2 min</option>
            <option value={300}>Toutes les 5 min</option>
          </select>
        </label>

        <Input
          label="Timeout sonde TCP (ms)"
          type="number"
          mono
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
        />
      </div>
    </div>
  );
}
