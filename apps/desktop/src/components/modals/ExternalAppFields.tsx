import { useEffect, useState } from "react";
import { ChevronDown, ChevronRight } from "lucide-react";
import type { ExternalAppConfig, Protocol } from "../../types/models";
import { Input } from "../ui/Input";

interface ExternalAppFieldsProps {
  protocol: Protocol;
  config: ExternalAppConfig;
  onChange: (next: { type: "external_app" } & ExternalAppConfig) => void;
}

export function ExternalAppFields({ protocol, config, onChange }: ExternalAppFieldsProps) {
  const [advancedOpen, setAdvancedOpen] = useState(() => Boolean(config.custom_args?.trim()));

  useEffect(() => {
    if (config.custom_args?.trim()) {
      setAdvancedOpen(true);
    }
  }, [config.custom_args]);

  return (
    <div className="flex flex-col gap-3 rounded-lg bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3">
      <Input
        label={protocol === "anydesk" ? "ID distant AnyDesk" : "ID distant RustDesk"}
        mono
        value={config.remote_id}
        onChange={(e) => onChange({ type: "external_app", ...config, remote_id: e.target.value })}
        placeholder="123 456 789"
      />

      <div className="rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)]/45">
        <button
          type="button"
          onClick={() => setAdvancedOpen((v) => !v)}
          className="w-full px-3 py-2 flex items-center gap-2 text-xs font-medium text-[var(--text-secondary)] hover:text-[var(--text-primary)] cursor-pointer transition-colors"
        >
          {advancedOpen ? (
            <ChevronDown className="w-3.5 h-3.5" />
          ) : (
            <ChevronRight className="w-3.5 h-3.5" />
          )}
          Options avancées
        </button>
        {advancedOpen && (
          <div className="px-3 pb-3">
            <Input
              label="Arguments additionnels"
              mono
              value={config.custom_args ?? ""}
              onChange={(e) =>
                onChange({
                  type: "external_app",
                  ...config,
                  custom_args: e.target.value || null,
                })
              }
              placeholder="--fullscreen"
            />
          </div>
        )}
      </div>
    </div>
  );
}
