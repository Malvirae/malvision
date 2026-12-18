import type { DashboardLayout, UiSettings, UiThemeMode } from "../../types/models";
import { SegmentedControl } from "../ui/SegmentedControl";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { SettingsRow } from "./SettingsRow";

interface SettingsGeneralTabProps {
  draft: UiSettings;
  onChange: React.Dispatch<React.SetStateAction<UiSettings>>;
}

export function SettingsGeneralTab({ draft, onChange }: SettingsGeneralTabProps) {
  return (
    <div className="flex flex-col">
      <h3 className="text-xs font-semibold uppercase tracking-wider text-[var(--text-muted)] pb-2">
        Apparence &amp; Fenêtre
      </h3>

      <SettingsRow
        title="Thème d'interface"
        description="Choisissez entre Obsidienne sombre ou Porcelaine claire."
      >
        <SegmentedControl<UiThemeMode>
          value={draft.theme_mode === "light" ? "light" : "dark"}
          onChange={(theme_mode) => onChange((prev) => ({ ...prev, theme_mode }))}
          options={[
            { value: "dark", label: "Obsidienne" },
            { value: "light", label: "Clair" },
          ]}
        />
      </SettingsRow>

      <SettingsRow
        title="Disposition du Cockpit"
        description="Vue par défaut sur l'onglet Accueil."
      >
        <SegmentedControl<DashboardLayout>
          value={draft.dashboard_layout === "cards" ? "cards" : "list"}
          onChange={(dashboard_layout) => onChange((prev) => ({ ...prev, dashboard_layout }))}
          options={[
            { value: "list", label: "Liste" },
            { value: "cards", label: "Cartes" },
          ]}
        />
      </SettingsRow>

      <SettingsRow
        title="Confirmer avant de quitter"
        description="Demande confirmation si des sessions actives sont encore ouvertes."
      >
        <ToggleSwitch
          checked={draft.confirm_exit_active_sessions}
          ariaLabel="Confirmer avant de quitter"
          onChange={(confirm_exit_active_sessions) =>
            onChange((prev) => ({ ...prev, confirm_exit_active_sessions }))
          }
        />
      </SettingsRow>

      <SettingsRow
        title="Réduire dans le tray à la fermeture"
        description="Garde Malvision actif dans la zone de notification Windows."
      >
        <ToggleSwitch
          checked={draft.close_to_tray}
          ariaLabel="Réduire dans le tray à la fermeture"
          onChange={(close_to_tray) => onChange((prev) => ({ ...prev, close_to_tray }))}
        />
      </SettingsRow>

      <SettingsRow
        title="Démarrer réduit dans le tray"
        description="Lance Malvision silencieusement en arrière-plan au démarrage."
      >
        <ToggleSwitch
          checked={draft.start_minimized}
          ariaLabel="Démarrer réduit dans le tray"
          onChange={(start_minimized) => onChange((prev) => ({ ...prev, start_minimized }))}
        />
      </SettingsRow>
    </div>
  );
}
