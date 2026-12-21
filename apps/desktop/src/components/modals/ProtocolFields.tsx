import { Plus, Trash2 } from "lucide-react";
import { pickPrivateKeyFile } from "../../lib/api";
import { parseWebTargetUrl } from "../../lib/connectionForm";
import type {
  Credential,
  KeyboardHookMode,
  PortForward,
  PortForwardKind,
  Protocol,
  ProtocolConfig,
} from "../../types/models";
import { Button } from "../ui/Button";
import { GlassSelect } from "../ui/GlassSelect";
import { Input } from "../ui/Input";
import { ExternalAppFields } from "./ExternalAppFields";

const KEYBOARD_HOOK_OPTIONS = [
  { value: "on_remote", label: "Toujours dans la session distante" },
  { value: "in_full_screen_only", label: "Plein écran uniquement" },
  { value: "on_local", label: "Garder sur ce PC" },
];

const PORT_FORWARD_KIND_OPTIONS = [
  { value: "local", label: "Local -L" },
  { value: "remote", label: "Remote -R" },
  { value: "dynamic", label: "SOCKS -D" },
];

interface ProtocolFieldsProps {
  protocol: Protocol;
  config: ProtocolConfig;
  sshKeyCredentials: Credential[];
  onChange: (next: ProtocolConfig) => void;
}

export function ProtocolFields({
  protocol,
  config,
  sshKeyCredentials,
  onChange,
}: ProtocolFieldsProps) {
  if (config.type === "rdp") {
    return (
      <div className="flex flex-col gap-3 rounded-lg bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3">
        <div className="grid grid-cols-2 gap-2.5">
          <Input
            label="Domaine Windows / AD"
            mono
            value={config.domain ?? ""}
            onChange={(e) => onChange({ ...config, domain: e.target.value || null })}
            placeholder="CORP"
          />
          <Input
            label="Passerelle RD Gateway"
            mono
            value={config.gateway_host ?? ""}
            onChange={(e) => onChange({ ...config, gateway_host: e.target.value || null })}
            placeholder="rdgw.exemple.fr"
          />
        </div>

        <div className="grid grid-cols-2 gap-2 text-xs">
          <label className="flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={config.dynamic_resolution}
              onChange={(e) =>
                onChange({ ...config, dynamic_resolution: e.target.checked })
              }
            />
            Résolution dynamique
          </label>
          <label className="flex items-start gap-2 cursor-pointer">
            <input
              type="checkbox"
              className="mt-0.5 shrink-0"
              checked={config.multi_monitor}
              onChange={(e) => onChange({ ...config, multi_monitor: e.target.checked })}
            />
            <span>
              Multi-écrans{" "}
              <span className="text-[10px] text-[var(--text-muted)]">
                (plein écran natif sur tous les écrans)
              </span>
            </span>
          </label>
          <label className="flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={config.redirect_clipboard}
              onChange={(e) =>
                onChange({ ...config, redirect_clipboard: e.target.checked })
              }
            />
            Presse-papiers
          </label>
          <label className="flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={config.redirect_drives}
              onChange={(e) => onChange({ ...config, redirect_drives: e.target.checked })}
            />
            Lecteurs locaux
          </label>
          <label className="flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={config.redirect_audio}
              onChange={(e) => onChange({ ...config, redirect_audio: e.target.checked })}
            />
            Audio
          </label>
          <label className="flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={config.redirect_printers}
              onChange={(e) => onChange({ ...config, redirect_printers: e.target.checked })}
            />
            Imprimantes
          </label>
        </div>

        <div className="flex flex-col gap-1 text-xs">
          <span className="font-medium text-[var(--text-secondary)]">Raccourcis clavier Windows</span>
          <GlassSelect
            size="sm"
            value={config.keyboard_hook_mode}
            options={KEYBOARD_HOOK_OPTIONS}
            onChange={(val) => onChange({ ...config, keyboard_hook_mode: val as KeyboardHookMode })}
            title="Raccourcis clavier Windows"
            className="w-full"
          />
        </div>
      </div>
    );
  }

  if (config.type === "ssh") {
    const addForward = () => {
      const next: PortForward = {
        kind: "local",
        bind_address: "127.0.0.1",
        bind_port: 8080,
        target_host: "127.0.0.1",
        target_port: 80,
      };
      onChange({ ...config, port_forwards: [...config.port_forwards, next] });
    };

    const updateForward = (idx: number, patch: Partial<PortForward>) => {
      const next = config.port_forwards.map((pf, i) => (i === idx ? { ...pf, ...patch } : pf));
      onChange({ ...config, port_forwards: next });
    };

    return (
      <div className="flex flex-col gap-3 rounded-lg bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3">
        <div className="grid grid-cols-2 gap-2.5">
          <div className="flex flex-col gap-1 text-xs">
            <span className="font-medium text-[var(--text-secondary)]">Clé SSH (Coffre)</span>
            <GlassSelect
              size="sm"
              value={config.private_key_credential_id ?? ""}
              options={[
                { value: "", label: "Aucune" },
                ...sshKeyCredentials.map((c) => ({ value: c.id, label: c.name })),
              ]}
              onChange={(val) => onChange({ ...config, private_key_credential_id: val || null })}
              title="Clé SSH (Coffre)"
              className="w-full"
            />
          </div>
          <Input
            label="Rebond (Jump Host)"
            mono
            value={config.jump_host ?? ""}
            onChange={(e) => onChange({ ...config, jump_host: e.target.value || null })}
            placeholder="user@bastion:22"
          />
        </div>

        <div className="flex items-end gap-1.5">
          <div className="flex-1">
            <Input
              label="Chemin clé privée locale (optionnel)"
              mono
              value={config.private_key_path ?? ""}
              onChange={(e) =>
                onChange({ ...config, private_key_path: e.target.value || null })
              }
              placeholder="C:\Users\...\id_ed25519"
            />
          </div>
          <Button
            size="md"
            type="button"
            onClick={() =>
              void pickPrivateKeyFile().then(
                (p) => p && onChange({ ...config, private_key_path: p }),
              )
            }
          >
            Parcourir
          </Button>
        </div>

        <Input
          label="Commande au démarrage"
          mono
          value={config.startup_command ?? ""}
          onChange={(e) => onChange({ ...config, startup_command: e.target.value || null })}
          placeholder="tmux attach || tmux new"
        />

        <div className="flex flex-col gap-1.5">
          <div className="flex items-center justify-between">
            <span className="text-xs font-medium text-[var(--text-secondary)]">
              Redirections de ports (Tunnels)
            </span>
            <Button size="xs" type="button" icon={<Plus className="w-3 h-3" />} onClick={addForward}>
              Ajouter
            </Button>
          </div>
          {config.port_forwards.map((pf, idx) => (
            <div key={idx} className="grid grid-cols-12 gap-1.5 items-center text-xs">
              <GlassSelect
                size="xs"
                value={pf.kind}
                options={PORT_FORWARD_KIND_OPTIONS}
                onChange={(val) => updateForward(idx, { kind: val as PortForwardKind })}
                title="Type de redirection"
                className="col-span-3 !px-1.5 !rounded"
              />
              <input
                type="number"
                value={pf.bind_port}
                onChange={(e) => updateForward(idx, { bind_port: Number(e.target.value) || 0 })}
                className="col-span-2 h-7 px-1.5 rounded bg-[var(--bg-surface)] border border-[var(--border-strong)] font-mono-code"
              />
              <input
                value={pf.target_host ?? ""}
                disabled={pf.kind === "dynamic"}
                onChange={(e) => updateForward(idx, { target_host: e.target.value || null })}
                placeholder="cible"
                className="col-span-4 h-7 px-1.5 rounded bg-[var(--bg-surface)] border border-[var(--border-strong)] font-mono-code disabled:opacity-40"
              />
              <input
                type="number"
                value={pf.target_port ?? ""}
                disabled={pf.kind === "dynamic"}
                onChange={(e) =>
                  updateForward(idx, {
                    target_port: e.target.value ? Number(e.target.value) : null,
                  })
                }
                placeholder="port"
                className="col-span-2 h-7 px-1.5 rounded bg-[var(--bg-surface)] border border-[var(--border-strong)] font-mono-code disabled:opacity-40"
              />
              <button
                type="button"
                onClick={() =>
                  onChange({
                    ...config,
                    port_forwards: config.port_forwards.filter((_, i) => i !== idx),
                  })
                }
                className="col-span-1 flex justify-center text-rose-400 cursor-pointer"
              >
                <Trash2 className="w-3.5 h-3.5" />
              </button>
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (config.type === "file_transfer") {
    return (
      <div className="flex flex-col gap-3 rounded-lg bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3">
        <div className="grid grid-cols-2 gap-2.5">
          <Input
            label="Chemin distant initial"
            mono
            value={config.initial_remote_path ?? ""}
            onChange={(e) =>
              onChange({ ...config, initial_remote_path: e.target.value || null })
            }
            placeholder="/var/www"
          />
          <Input
            label="Timeout (secondes)"
            type="number"
            mono
            value={config.timeout_secs}
            onChange={(e) =>
              onChange({ ...config, timeout_secs: Math.max(1, Number(e.target.value) || 30) })
            }
          />
        </div>
        <div className="flex items-center gap-4 text-xs">
          <label className="flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={config.passive_mode}
              onChange={(e) => onChange({ ...config, passive_mode: e.target.checked })}
            />
            Mode passif
          </label>
          {protocol === "ftps" && (
            <label className="flex items-center gap-2 cursor-pointer">
              <input
                type="checkbox"
                checked={config.accept_invalid_certs}
                onChange={(e) =>
                  onChange({ ...config, accept_invalid_certs: e.target.checked })
                }
              />
              Accepter certificats auto-signés
            </label>
          )}
        </div>
      </div>
    );
  }

  if (config.type === "web") {
    const parsedWeb = parseWebTargetUrl(config.url);
    return (
      <div className="flex flex-col gap-3 rounded-lg bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3">
        <div className="flex flex-col gap-1">
          <Input
            label="URL cible"
            mono
            value={config.url}
            onChange={(e) => onChange({ ...config, url: e.target.value })}
            placeholder="https://192.168.1.249 ou https://proxmox.lan:8006"
          />
          <p className="text-[11px] font-mono-code text-[var(--text-muted)]">
            {parsedWeb
              ? `Hôte détecté : ${parsedWeb.host} · Port ${parsedWeb.port}`
              : "Préfixe https:// ajouté automatiquement si absent"}
          </p>
        </div>
        <div className="flex items-center gap-4 text-xs">
          <label className="flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={config.isolated_session}
              onChange={(e) =>
                onChange({ ...config, isolated_session: e.target.checked })
              }
            />
            Session isolée
          </label>
          <label className="flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={config.ignore_cert_errors}
              onChange={(e) =>
                onChange({ ...config, ignore_cert_errors: e.target.checked })
              }
            />
            Ignorer erreurs TLS
          </label>
        </div>
      </div>
    );
  }

  return (
    <ExternalAppFields
      protocol={protocol}
      config={config}
      onChange={(next) => onChange(next)}
    />
  );
}
