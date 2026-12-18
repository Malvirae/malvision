import { invoke } from "@tauri-apps/api/core";
import type {
  DnsResult,
  HostProbeResult,
  MergedConnection,
  NetworkDiagTarget,
  PortCheckResult,
} from "../types/models";

export const netApi = {
  getProbeStatuses: () => invoke<HostProbeResult[]>("net_get_probe_statuses"),
  probeAllNow: () => invoke<HostProbeResult[]>("net_probe_all_now"),
  probeConnection: (connectionId: string) =>
    invoke<HostProbeResult>("net_probe_connection", { connectionId }),
  diagDns: (host: string) => invoke<DnsResult>("net_diag_dns", { host }),
  diagPorts: (host: string, extraPorts: number[]) =>
    invoke<PortCheckResult[]>("net_diag_ports", { host, extraPorts }),
  diagPingStart: (diagId: string, host: string, count: number) =>
    invoke<void>("net_diag_ping_start", { diagId, host, count }),
  diagTracerouteStart: (diagId: string, host: string, maxHops: number) =>
    invoke<void>("net_diag_traceroute_start", { diagId, host, maxHops }),
  diagCancel: (diagId: string) => invoke<boolean>("net_diag_cancel", { diagId }),
  wolWakeAndWait: (connectionId: string) =>
    invoke<void>("net_wol_wake_and_wait", { connectionId }),
  wolCancelWait: (connectionId: string) =>
    invoke<boolean>("net_wol_cancel_wait", { connectionId }),
};

export function extractDiagTarget(item: MergedConnection): NetworkDiagTarget {
  const conn = item.connection;
  if (conn.protocol === "web" && conn.protocol_config.type === "web") {
    try {
      const raw = conn.protocol_config.url.trim();
      const parsed = new URL(raw.includes("://") ? raw : `https://${raw}`);
      const port = parsed.port
        ? Number(parsed.port)
        : parsed.protocol === "http:"
          ? 80
          : 443;
      return {
        host: parsed.hostname || conn.host,
        port: Number.isFinite(port) && port > 0 ? port : 443,
        name: conn.name,
      };
    } catch {
      return { host: conn.host, port: conn.port ?? 443, name: conn.name };
    }
  }

  const defaultPort =
    conn.protocol === "rdp"
      ? 3389
      : conn.protocol === "ssh" || conn.protocol === "sftp"
        ? 22
        : conn.protocol === "ftps" || conn.protocol === "ftp"
          ? 21
          : 80;

  return {
    host: conn.host,
    port: conn.port ?? defaultPort,
    name: conn.name,
  };
}
