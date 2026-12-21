import type { MergedConnection, Protocol } from "../types/models";

export function isExternalAppProtocol(protocol: Protocol): boolean {
  return protocol === "anydesk" || protocol === "rustdesk";
}

export function getExternalRemoteId(item: MergedConnection): string {
  const cfg = item.connection.protocol_config;
  if (cfg.type === "external_app" && cfg.remote_id.trim()) {
    return cfg.remote_id.trim();
  }
  return item.connection.host;
}

export function shouldThrottleExternalLaunch(
  lastLaunchMap: Map<string, number>,
  connectionId: string,
  nowMs: number,
  windowMs = 800,
): boolean {
  const prev = lastLaunchMap.get(connectionId);
  if (prev !== undefined && nowMs - prev < windowMs) {
    return true;
  }
  lastLaunchMap.set(connectionId, nowMs);
  return false;
}
