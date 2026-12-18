import type { Protocol, ProtocolConfig } from "../types/models";

export interface ParsedWebUrl {
  url: string;
  host: string;
  port: number;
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
    return Boolean(config.remote_id.trim());
  }
  return Boolean(host.trim());
}
