import { useEffect, useRef, useState } from "react";
import { Activity, ArrowDownUp, Info, Plug, Shield, Sliders, X } from "lucide-react";
import type { ToastTone } from "../../hooks/useToasts";
import type { UiSettings, UpdateCheckResultDto, VaultSummary } from "../../types/models";
import { Button } from "../ui/Button";
import { SettingsAboutSection } from "./SettingsAboutSection";
import { SettingsDataSection } from "./SettingsDataSection";
import { SettingsGeneralTab } from "./SettingsGeneralTab";
import { SettingsNetworkSection } from "./SettingsNetworkSection";
import { SettingsProtocolsSection } from "./SettingsProtocolsSection";
import { SettingsSecurityTab } from "./SettingsSecurityTab";

type SettingsTabId = "general" | "security" | "network" | "protocols" | "data" | "about";

interface SettingsModalProps {
  open: boolean;
  appVersion: string;
  settings: UiSettings;
  vaults: VaultSummary[];
  personalVaultId: string;
  dataDir: string;
  isPortable: boolean;
  onClose: () => void;
  onSave: (next: UiSettings) => Promise<void>;
  onDataMutated: () => Promise<void>;
  onCheckUpdatesNow?: () => Promise<UpdateCheckResultDto>;
  onOpenWhatsNew?: () => void;
  onToast?: (title: string, tone?: ToastTone, detail?: string) => void;
}

const TABS: { id: SettingsTabId; label: string; icon: React.ReactNode }[] = [
  { id: "general", label: "Général", icon: <Sliders className="w-3.5 h-3.5" /> },
  { id: "security", label: "Sécurité", icon: <Shield className="w-3.5 h-3.5" /> },
  { id: "network", label: "Réseau", icon: <Activity className="w-3.5 h-3.5" /> },
  { id: "protocols", label: "Protocoles", icon: <Plug className="w-3.5 h-3.5" /> },
  { id: "data", label: "Import / Export", icon: <ArrowDownUp className="w-3.5 h-3.5" /> },
  { id: "about", label: "À propos", icon: <Info className="w-3.5 h-3.5" /> },
];

export function SettingsModal({
  open,
  appVersion,
  settings,
  vaults,
  personalVaultId,
  dataDir,
  isPortable,
  onClose,
  onSave,
  onDataMutated,
  onCheckUpdatesNow,
  onOpenWhatsNew,
  onToast,
}: SettingsModalProps) {
  const [activeTab, setActiveTab] = useState<SettingsTabId>("general");
  const [draft, setDraft] = useState<UiSettings>(settings);
  const [busy, setBusy] = useState(false);
  const wasOpenRef = useRef(false);

  useEffect(() => {
    if (open && !wasOpenRef.current) {
      setDraft(settings);
      setActiveTab("general");
    }
    wasOpenRef.current = open;
  }, [open, settings]);

  useEffect(() => {
    if (!open) return;
    document.documentElement.setAttribute(
      "data-theme",
      draft.theme_mode === "light" ? "light" : "dark",
    );
  }, [open, draft.theme_mode]);

  if (!open) return null;

  const handleCancel = () => {
    document.documentElement.setAttribute(
      "data-theme",
      settings.theme_mode === "light" ? "light" : "dark",
    );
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
    <div
      className="glass-backdrop-in fixed inset-0 z-50 flex items-center justify-center bg-black/45 backdrop-blur-md p-4"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) handleCancel();
      }}
    >
      <div className="lg-modal glass-modal-in w-[760px] max-w-[92vw] h-[540px] max-h-[85vh] flex flex-col rounded-[24px] overflow-hidden">
        <div className="relative z-10 flex items-center justify-between px-5 py-3.5 border-b border-[var(--border-subtle)] shrink-0">
          <div>
            <h2 className="text-sm font-semibold text-[var(--text-primary)]">Paramètres</h2>
            <p className="text-[11px] text-[var(--text-muted)] mt-0.5">
              Préférences locales · Malvision{" "}
              <span className="font-mono-code tabular-nums">{appVersion}</span>
            </p>
          </div>
          <button
            type="button"
            onClick={handleCancel}
            className="motion-fast p-1.5 rounded-full text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="relative z-10 flex-1 min-h-0 flex">
          <nav className="w-48 shrink-0 p-3 border-r border-[var(--border-subtle)] bg-black/10 flex flex-col gap-1">
            {TABS.map((t) => {
              const active = activeTab === t.id;
              return (
                <button
                  key={t.id}
                  type="button"
                  onClick={() => setActiveTab(t.id)}
                  className={`motion-fast h-9 px-3 rounded-xl flex items-center gap-2.5 text-xs font-medium text-left cursor-pointer ${
                    active
                      ? "lg-tab-active text-[var(--text-primary)]"
                      : "text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)]"
                  }`}
                >
                  <span
                    className={`relative z-10 shrink-0 ${
                      active ? "text-[var(--accent-hover)]" : "opacity-75"
                    }`}
                  >
                    {t.icon}
                  </span>
                  <span className="relative z-10 truncate">{t.label}</span>
                </button>
              );
            })}
          </nav>

          <div className="flex-1 min-w-0 overflow-y-auto px-6 py-4">
            <div key={activeTab} className="view-fade-in">
              {activeTab === "general" && <SettingsGeneralTab draft={draft} onChange={setDraft} />}
              {activeTab === "security" && <SettingsSecurityTab draft={draft} onChange={setDraft} />}
              {activeTab === "network" && <SettingsNetworkSection draft={draft} onChange={setDraft} />}
              {activeTab === "protocols" && (
                <SettingsProtocolsSection draft={draft} onChange={setDraft} />
              )}
              {activeTab === "data" && (
                <SettingsDataSection
                  vaults={vaults}
                  personalVaultId={personalVaultId}
                  onDataMutated={onDataMutated}
                  onToast={onToast}
                />
              )}
              {activeTab === "about" && (
                <SettingsAboutSection
                  draft={draft}
                  onChange={setDraft}
                  dataDir={dataDir}
                  isPortable={isPortable}
                  onCheckUpdatesNow={onCheckUpdatesNow}
                  onOpenWhatsNew={onOpenWhatsNew}
                  onToast={onToast}
                />
              )}
            </div>
          </div>
        </div>

        <div className="relative z-10 flex items-center justify-end gap-2 px-5 py-3.5 border-t border-[var(--border-subtle)] shrink-0">
          <Button variant="ghost" onClick={handleCancel}>
            Annuler
          </Button>
          <Button variant="primary" disabled={busy} onClick={() => void handleSave()}>
            Enregistrer
          </Button>
        </div>
      </div>
    </div>
  );
}
