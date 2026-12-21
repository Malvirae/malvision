import type { Protocol, ProtocolConfig } from "../types/models";
import { createDefaultProtocolConfig, getProtocolMeta } from "./protocols";

export interface ParsedWebUrl {
  url: string;
  host: string;
  port: number;
}

export function stripPortSuffix(raw: string): string {
  const trimmed = raw.trim();
  const idx = trimmed.lastIndexOf(":");
  if (idx > 0 && trimmed.indexOf(":") === idx) {
    const right = trimmed.slice(idx + 1);
    if (right.length > 0 && /^\d+$/.test(right)) {
      return trimmed.slice(0, idx).trim();
    }
  }
  return trimmed;
}

export function buildConfigOnProtocolSwitch(
  next: Protocol,
  currentHost: string,
  currentConfig: ProtocolConfig,
): { protocolConfig: ProtocolConfig; portText: string; nextHost: string } {
  const meta = getProtocolMeta(next);
  const candidate =
    currentConfig.type === "external_app"
      ? currentConfig.remote_id.trim() || currentHost.trim()
      : currentConfig.type === "web"
        ? parseWebTargetUrl(currentConfig.url)?.host || currentHost.trim()
        : currentHost.trim();
  const nextCfg = createDefaultProtocolConfig(next);
  if (next === "web" && nextCfg.type === "web" && candidate) {
    nextCfg.url = candidate.includes("://") ? candidate : `https://${candidate}`;
  } else if ((next === "anydesk" || next === "rustdesk") && nextCfg.type === "external_app") {
    nextCfg.remote_id = stripPortSuffix(candidate);
    if (currentConfig.type === "external_app") {
      nextCfg.custom_args = currentConfig.custom_args;
    }
  }
  const nextHost =
    next !== "anydesk" && next !== "rustdesk" && !currentHost.trim() && candidate
      ? stripPortSuffix(candidate)
      : currentHost;
  return {
    protocolConfig: nextCfg,
    portText: meta.defaultPort ? String(meta.defaultPort) : "",
    nextHost,
  };
}

export function parseWebTargetUrl(raw: string): ParsedWebUrl | null {
  const trimmed = raw.trim();
  if (!trimmed || /[\s\u0000-\u001F\u007F]/.test(trimmed)) {
    return null;
  }

  const hasExplicitScheme =
    trimmed.startsWith("https://") || trimmed.startsWith("http://");
  const hasOtherScheme =
    !hasExplicitScheme &&
    (trimmed.includes("://") || /^[a-zA-Z]+:(?!\d)/.test(trimmed));
  if (hasOtherScheme) {
    return null;
  }

  const candidate = hasExplicitScheme ? trimmed : `https://${trimmed}`;
  try {
    const parsed = new URL(candidate);
    if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
      return null;
    }
    const host = parsed.hostname.replace(/^\[|\]$/g, "");
    if (!host || host.startsWith("-")) {
      return null;
    }
    const port = parsed.port
      ? Number(parsed.port)
      : parsed.protocol === "http:"
        ? 80
        : 443;
    if (!Number.isInteger(port) || port < 1 || port > 65535) {
      return null;
    }
    return { url: candidate, host, port };
  } catch {
    return null;
  }
}

export function isConnectionFormValid(
  protocol: Protocol,
  name: string,
  host: string,
  config: ProtocolConfig,
): boolean {
  if (!name.trim()) return false;
  if (protocol === "web" && config.type === "web") {
    return parseWebTargetUrl(config.url) !== null;
  }
  if (
    (protocol === "anydesk" || protocol === "rustdesk") &&
    config.type === "external_app"
  ) {
    return Boolean(stripPortSuffix(config.remote_id));
  }
  return Boolean(host.trim());
}

export interface ResolvedConnectionTarget {
  host: string;
  port: number | null;
  username: string | null;
  protocolConfig: ProtocolConfig;
}

export function resolveConnectionTarget(
  protocol: Protocol,
  host: string,
  portText: string,
  username: string,
  protocolConfig: ProtocolConfig,
): { ok: true; data: ResolvedConnectionTarget } | { ok: false; error: string } {
  const isExternalApp = protocol === "anydesk" || protocol === "rustdesk";
  if (protocol === "web" && protocolConfig.type === "web") {
    const parsed = parseWebTargetUrl(protocolConfig.url);
    if (!parsed) {
      return { ok: false, error: "URL Web invalide (utilisez http:// ou https://)." };
    }
    return {
      ok: true,
      data: {
        host: parsed.host,
        port: parsed.port,
        username: username.trim() || null,
        protocolConfig: { ...protocolConfig, url: parsed.url },
      },
    };
  }
  if (isExternalApp && protocolConfig.type === "external_app") {
    const rid = stripPortSuffix(protocolConfig.remote_id);
    if (!rid) {
      return { ok: false, error: "Veuillez renseigner un identifiant distant valide." };
    }
    return {
      ok: true,
      data: {
        host: rid,
        port: null,
        username: null,
        protocolConfig: { ...protocolConfig, remote_id: rid },
      },
    };
  }
  return {
    ok: true,
    data: {
      host: host.trim(),
      port: portText.trim() ? Number(portText.trim()) : null,
      username: username.trim() || null,
      protocolConfig,
    },
  };
}
