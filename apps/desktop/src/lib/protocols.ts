import type { Protocol, ProtocolConfig } from "../types/models";

export interface ProtocolMeta {
  id: Protocol;
  label: string;
  badge: string;
  defaultPort: number | null;
  accent: string;
  softBg: string;
}

export const PROTOCOLS: ProtocolMeta[] = [
  {
    id: "rdp",
    label: "RDP",
    badge: "RDP",
    defaultPort: 3389,
    accent: "#38BDF8",
    softBg: "rgba(56, 189, 248, 0.14)",
  },
  {
    id: "ssh",
    label: "SSH",
    badge: "SSH",
    defaultPort: 22,
    accent: "#34D399",
    softBg: "rgba(52, 211, 153, 0.14)",
  },
  {
    id: "sftp",
    label: "SFTP",
    badge: "SFTP",
    defaultPort: 22,
    accent: "#A78BFA",
    softBg: "rgba(167, 139, 250, 0.14)",
  },
  {
    id: "ftps",
    label: "FTPS",
    badge: "FTPS",
    defaultPort: 21,
    accent: "#F472B6",
    softBg: "rgba(244, 114, 182, 0.14)",
  },
  {
    id: "ftp",
    label: "FTP",
    badge: "FTP",
    defaultPort: 21,
    accent: "#FB923C",
    softBg: "rgba(251, 146, 60, 0.14)",
  },
  {
    id: "web",
    label: "Web",
    badge: "WEB",
    defaultPort: 443,
    accent: "#818CF8",
    softBg: "rgba(129, 140, 248, 0.14)",
  },
  {
    id: "anydesk",
    label: "AnyDesk",
    badge: "ANY",
    defaultPort: null,
    accent: "#F87171",
    softBg: "rgba(248, 113, 113, 0.14)",
  },
  {
    id: "rustdesk",
    label: "RustDesk",
    badge: "RDK",
    defaultPort: null,
    accent: "#FBBF24",
    softBg: "rgba(251, 191, 36, 0.14)",
  },
];

export function getProtocolMeta(protocol: Protocol): ProtocolMeta {
  return PROTOCOLS.find((p) => p.id === protocol) ?? PROTOCOLS[0];
}

export function createDefaultProtocolConfig(protocol: Protocol): ProtocolConfig {
  switch (protocol) {
    case "rdp":
      return {
        type: "rdp",
        domain: null,
        dynamic_resolution: true,
        custom_resolution: null,
        redirect_clipboard: true,
        redirect_drives: false,
        redirect_audio: false,
        redirect_printers: false,
        multi_monitor: false,
        gateway_host: null,
        keyboard_hook_mode: "on_remote",
      };
    case "ssh":
      return {
        type: "ssh",
        private_key_credential_id: null,
        private_key_path: null,
        jump_host: null,
        port_forwards: [],
        startup_command: null,
      };
    case "sftp":
    case "ftps":
    case "ftp":
      return {
        type: "file_transfer",
        initial_remote_path: null,
        passive_mode: true,
        accept_invalid_certs: false,
        timeout_secs: 30,
      };
    case "web":
      return {
        type: "web",
        url: "",
        ignore_cert_errors: false,
        isolated_session: true,
        custom_user_agent: null,
      };
    case "anydesk":
    case "rustdesk":
      return {
        type: "external_app",
        remote_id: "",
        custom_args: null,
      };
  }
}

export function formatHostPort(host: string, protocol: Protocol, port: number | null): string {
  if (protocol === "anydesk" || protocol === "rustdesk") return host;
  const effective = port ?? getProtocolMeta(protocol).defaultPort;
  if (!effective) return host;
  if (host.includes(":") && !host.startsWith("[")) {
    return `[${host}]:${effective}`;
  }
  return `${host}:${effective}`;
}
