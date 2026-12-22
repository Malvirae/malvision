import type { UiSettings } from "../../types/models";
import { GlassSelect } from "../ui/GlassSelect";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { SettingsRow } from "./SettingsRow";

interface SettingsSecurityTabProps {
  draft: UiSettings;
  onChange: React.Dispatch<React.SetStateAction<UiSettings>>;
}

export function SettingsSecurityTab({ draft, onChange }: SettingsSecurityTabProps) {
  return (
    <div className="flex flex-col">
      <h3 className="text-xs font-semibold uppercase tracking-wider text-[var(--text-muted)] pb-2">
        Sécurité Zero-Trust &amp; Verrouillage
      </h3>

      <SettingsRow
        title="Effacement du presse-papiers"
        description="Purge automatique des secrets copiés après ce délai (5 à 300 s)."
      >
        <div className="flex items-center gap-1.5">
          <input
            type="number"
            min={5}
            max={300}
            value={draft.clipboard_clear_secs}
            onChange={(e) =>
              onChange((prev) => ({
                ...prev,
                clipboard_clear_secs: Math.max(5, Math.min(300, Number(e.target.value) || 20)),
              }))
            }
            className="font-mono-code w-20 h-8 px-2.5 rounded-xl glass-input text-xs text-right text-[var(--text-primary)] focus:outline-none"
          />
          <span className="text-[11px] text-[var(--text-muted)]">sec</span>
        </div>
      </SettingsRow>

      <SettingsRow
        title="Verrouiller sur session Windows (Win+L / veille)"
        description="Applique le verrouillage sélectif sur Win+L, veille ou déconnexion de session (les coffres réglés pour rester ouverts le restent)."
      >
        <ToggleSwitch
          checked={draft.lock_on_windows_lock}
          ariaLabel="Verrouiller sur Win+L"
          onChange={(lock_on_windows_lock) =>
            onChange((prev) => ({ ...prev, lock_on_windows_lock }))
          }
        />
      </SettingsRow>

      <SettingsRow
        title="Verrouillage automatique après inactivité"
        description="Mesuré via GetLastInputInfo (compatible RDP). « Jamais » désactive tout verrouillage temporel ; les coffres réglés pour rester ouverts le restent."
      >
        <GlassSelect
          size="sm"
          value={String(draft.idle_lock_minutes)}
          options={[
            { value: "0", label: "Jamais (désactivé)" },
            { value: "5", label: "5 minutes" },
            { value: "15", label: "15 minutes" },
            { value: "30", label: "30 minutes" },
            { value: "60", label: "60 minutes" },
          ]}
          onChange={(val) =>
            onChange((prev) => ({
              ...prev,
              idle_lock_minutes: Math.max(0, Math.min(240, Number(val) || 0)),
            }))
          }
          title="Verrouillage automatique après inactivité"
          className="min-w-[132px]"
        />
      </SettingsRow>

      <SettingsRow
        title="Verrouiller lors de la réduction dans le tray"
        description={
          draft.close_to_tray
            ? "Verrouille les coffres protégés dès que la fenêtre est masquée dans le tray."
            : "Activez « Réduire dans le tray » dans Général pour utiliser cette option."
        }
        disabled={!draft.close_to_tray}
      >
        <ToggleSwitch
          checked={draft.lock_on_tray_minimize}
          disabled={!draft.close_to_tray}
          ariaLabel="Verrouiller lors de la réduction dans le tray"
          onChange={(lock_on_tray_minimize) =>
            onChange((prev) => ({ ...prev, lock_on_tray_minimize }))
          }
        />
      </SettingsRow>

      <SettingsRow
        title="Transmettre automatiquement le mot de passe à RustDesk (--password)"
        description="Activé par défaut : RustDesk Windows impose le passage du mot de passe en argument CLI (--password). Désactivez pour utiliser uniquement le presse-papiers sécurisé."
      >
        <ToggleSwitch
          checked={draft.allow_rustdesk_cli_password}
          ariaLabel="Transmettre automatiquement le mot de passe à RustDesk"
          onChange={(allow_rustdesk_cli_password) =>
            onChange((prev) => ({ ...prev, allow_rustdesk_cli_password }))
          }
        />
      </SettingsRow>
    </div>
  );
}
