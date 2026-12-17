import type { ITheme } from "@xterm/xterm";
import type { ISearchOptions } from "@xterm/addon-search";

const FONT_SIZE_KEY = "malvision.ssh.fontSize";
const DEFAULT_FONT_SIZE = 13;

export const SSH_FONT_FAMILY =
  "'Cascadia Code', 'JetBrains Mono', 'Fira Code', Consolas, ui-monospace, monospace";

export const OBSIDIAN_XTERM_THEME: ITheme = {
  background: "#090A0D",
  foreground: "#E5E7EB",
  cursor: "#818CF8",
  cursorAccent: "#090A0D",
  selectionBackground: "rgba(99, 102, 241, 0.35)",
  selectionInactiveBackground: "rgba(99, 102, 241, 0.2)",
  black: "#111827",
  red: "#F87171",
  green: "#34D399",
  yellow: "#FBBF24",
  blue: "#60A5FA",
  magenta: "#C084FC",
  cyan: "#22D3EE",
  white: "#E5E7EB",
  brightBlack: "#4B5563",
  brightRed: "#FCA5A5",
  brightGreen: "#6EE7B7",
  brightYellow: "#FDE68A",
  brightBlue: "#93C5FD",
  brightMagenta: "#D8B4FE",
  brightCyan: "#67E8F9",
  brightWhite: "#F9FAFB",
};

export const LIGHT_XTERM_THEME: ITheme = {
  background: "#FFFFFF",
  foreground: "#0F172A",
  cursor: "#4F46E5",
  cursorAccent: "#FFFFFF",
  selectionBackground: "rgba(79, 70, 229, 0.22)",
  selectionInactiveBackground: "rgba(79, 70, 229, 0.12)",
  black: "#1E293B",
  red: "#DC2626",
  green: "#059669",
  yellow: "#D97706",
  blue: "#2563EB",
  magenta: "#7C3AED",
  cyan: "#0891B2",
  white: "#475569",
  brightBlack: "#64748B",
  brightRed: "#EF4444",
  brightGreen: "#10B981",
  brightYellow: "#F59E0B",
  brightBlue: "#3B82F6",
  brightMagenta: "#8B5CF6",
  brightCyan: "#06B6D4",
  brightWhite: "#0F172A",
};

export function getXtermTheme(): ITheme {
  const attr = document.documentElement.getAttribute("data-theme");
  return attr === "light" ? LIGHT_XTERM_THEME : OBSIDIAN_XTERM_THEME;
}

export function getSearchDecorations(): NonNullable<ISearchOptions["decorations"]> {
  const isLight = document.documentElement.getAttribute("data-theme") === "light";
  if (isLight) {
    return {
      matchBackground: "#C7D2FE",
      matchBorder: "#6366F1",
      matchOverviewRuler: "#6366F1",
      activeMatchBackground: "#FBBF24",
      activeMatchBorder: "#B45309",
      activeMatchColorOverviewRuler: "#D97706",
    };
  }
  return {
    matchBackground: "#3730A3",
    matchBorder: "#818CF8",
    matchOverviewRuler: "#818CF8",
    activeMatchBackground: "#D97706",
    activeMatchBorder: "#FDE68A",
    activeMatchColorOverviewRuler: "#F59E0B",
  };
}

export function loadSavedFontSize(): number {
  try {
    const raw = localStorage.getItem(FONT_SIZE_KEY);
    const parsed = raw ? Number(raw) : DEFAULT_FONT_SIZE;
    if (Number.isFinite(parsed) && parsed >= 11 && parsed <= 22) {
      return Math.round(parsed);
    }
  } catch {
    // Ignore storage access failures.
  }
  return DEFAULT_FONT_SIZE;
}

export function saveFontSize(size: number): number {
  const clamped = Math.max(11, Math.min(22, Math.round(size)));
  try {
    localStorage.setItem(FONT_SIZE_KEY, String(clamped));
  } catch {
    // Ignore storage access failures.
  }
  return clamped;
}

export function encodeBase64Utf8(text: string): string {
  const bytes = new TextEncoder().encode(text);
  let binary = "";
  for (let i = 0; i < bytes.length; i += 1) {
    binary += String.fromCharCode(bytes[i]);
  }
  return btoa(binary);
}

export function decodeBase64ToUint8Array(b64: string): Uint8Array {
  const binary = atob(b64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) {
    bytes[i] = binary.charCodeAt(i);
  }
  return bytes;
}
