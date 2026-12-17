import type { FileEntry } from "../../types/models";

export type FileSortField = "name" | "size" | "modified";
export type FileSortDirection = "asc" | "desc";

export interface PathSegment {
  label: string;
  path: string;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} o`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} Ko`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} Mo`;
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} Go`;
}

export function formatSpeed(bytesPerSec: number): string {
  if (bytesPerSec <= 0) return "";
  if (bytesPerSec < 1024) return `${bytesPerSec} o/s`;
  if (bytesPerSec < 1024 * 1024) return `${(bytesPerSec / 1024).toFixed(1)} Ko/s`;
  return `${(bytesPerSec / (1024 * 1024)).toFixed(1)} Mo/s`;
}

export function formatFileDate(iso: string | null): string {
  if (!iso) return "—";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "—";
  return d.toLocaleString("fr-FR", {
    day: "2-digit",
    month: "2-digit",
    year: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function joinRemotePath(base: string, name: string): string {
  const cleanName = name.replace(/^\/+|\/+$/g, "");
  if (!cleanName) return base || "/";
  if (!base || base === "/") return `/${cleanName}`;
  return `${base.replace(/\/+$/, "")}/${cleanName}`;
}

export function parentRemotePath(path: string): string {
  const trimmed = path.replace(/\/+$/, "");
  if (!trimmed || trimmed === "/") return "/";
  const idx = trimmed.lastIndexOf("/");
  if (idx <= 0) return "/";
  return trimmed.slice(0, idx);
}

export function parentLocalPath(path: string): string {
  const clean = path.replace(/[\\/]+$/, "");
  if (/^[A-Za-z]:$/.test(clean)) return `${clean}\\`;
  const idx = Math.max(clean.lastIndexOf("\\"), clean.lastIndexOf("/"));
  if (idx < 0) return clean || "C:\\";
  const parent = clean.slice(0, idx);
  if (/^[A-Za-z]:$/.test(parent)) return `${parent}\\`;
  return parent || "/";
}

export function buildPathBreadcrumbs(path: string, isRemote: boolean): PathSegment[] {
  if (isRemote) {
    const clean = path.replace(/^\/+|\/+$/g, "");
    const parts = clean ? clean.split("/").filter(Boolean) : [];
    const out: PathSegment[] = [{ label: "/", path: "/" }];
    let acc = "";
    for (const part of parts) {
      acc = `${acc}/${part}`;
      out.push({ label: part, path: acc });
    }
    return out;
  }

  const normalized = path.replace(/\//g, "\\");
  const driveMatch = normalized.match(/^([A-Za-z]:\\?)(.*)$/);
  if (driveMatch) {
    const root = driveMatch[1].endsWith("\\") ? driveMatch[1] : `${driveMatch[1]}\\`;
    const rest = driveMatch[2].split("\\").filter(Boolean);
    const out: PathSegment[] = [{ label: root.replace(/\\$/, ""), path: root }];
    let acc = root.replace(/\\$/, "");
    for (const part of rest) {
      acc = `${acc}\\${part}`;
      out.push({ label: part, path: acc });
    }
    return out;
  }

  return [{ label: path || "/", path: path || "/" }];
}

export function sortFileEntries(
  entries: FileEntry[],
  field: FileSortField,
  direction: FileSortDirection,
): FileEntry[] {
  const mult = direction === "asc" ? 1 : -1;
  return [...entries].sort((a, b) => {
    if (a.is_dir !== b.is_dir) return a.is_dir ? -1 : 1;
    if (field === "size") {
      if (a.size !== b.size) return (a.size - b.size) * mult;
    } else if (field === "modified") {
      const ta = a.modified_at ? new Date(a.modified_at).getTime() : 0;
      const tb = b.modified_at ? new Date(b.modified_at).getTime() : 0;
      if (ta !== tb) return (ta - tb) * mult;
    }
    return a.name.toLowerCase().localeCompare(b.name.toLowerCase()) * mult;
  });
}

export function looksEditableAsText(name: string): boolean {
  const lower = name.toLowerCase();
  if (!lower.includes(".")) return true;
  const exts = [
    ".txt", ".md", ".json", ".yaml", ".yml", ".toml", ".ini", ".conf", ".cfg",
    ".env", ".log", ".sh", ".bash", ".zsh", ".ps1", ".bat", ".py", ".rs", ".ts",
    ".tsx", ".js", ".jsx", ".css", ".html", ".xml", ".sql", ".service", ".nginx",
  ];
  return exts.some((ext) => lower.endsWith(ext));
}
