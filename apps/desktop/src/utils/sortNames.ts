import type { MergedConnection, MergedFolder } from "../types/models";

const DIACRITIC_RE = /[\u0300-\u036f]/g;
const DIGIT_RE = /^[0-9]+/;

function foldLetter(ch: string): string {
  return ch
    .toLowerCase()
    .normalize("NFD")
    .replace(DIACRITIC_RE, "")
    .replace(/œ/g, "o")
    .replace(/æ/g, "a");
}

function isLetterOrDigit(ch: string): boolean {
  const folded = foldLetter(ch);
  return /[\p{L}\p{N}]/u.test(folded);
}

interface Token {
  bucket: 0 | 1 | 2;
  value: string;
}

function tokenize(input: string): Token[] {
  const out: Token[] = [];
  let i = 0;
  while (i < input.length) {
    const slice = input.slice(i);
    const digitMatch = DIGIT_RE.exec(slice);
    if (digitMatch) {
      out.push({ bucket: 1, value: digitMatch[0] });
      i += digitMatch[0].length;
      continue;
    }
    const ch = input[i];
    i += ch.length;
    if (isLetterOrDigit(ch)) {
      out.push({ bucket: 2, value: foldLetter(ch) });
    } else {
      out.push({ bucket: 0, value: ch });
    }
  }
  return out;
}

function compareDigits(a: string, b: string): number {
  const ta = a.replace(/^0+/, "");
  const tb = b.replace(/^0+/, "");
  if (ta.length !== tb.length) return ta.length - tb.length;
  if (ta !== tb) return ta < tb ? -1 : 1;
  return a.length - b.length;
}

/**
 * Symbol-first natural comparator matching Windows/v1 ordering:
 * symbols (`!`, `#`, `-`, `_`, …) < digits (`2 < 10`) < letters (case/diacritic-insensitive).
 */
export function compareDisplayNames(a: string, b: string): number {
  const ta = tokenize(a);
  const tb = tokenize(b);
  const len = Math.min(ta.length, tb.length);
  for (let i = 0; i < len; i += 1) {
    const x = ta[i];
    const y = tb[i];
    if (x.bucket !== y.bucket) return x.bucket - y.bucket;
    if (x.bucket === 1) {
      const d = compareDigits(x.value, y.value);
      if (d !== 0) return d;
    } else if (x.bucket === 0) {
      const diff = (x.value.codePointAt(0) ?? 0) - (y.value.codePointAt(0) ?? 0);
      if (diff !== 0) return diff;
    } else if (x.value !== y.value) {
      return x.value < y.value ? -1 : 1;
    }
  }
  if (ta.length !== tb.length) return ta.length - tb.length;
  return a < b ? -1 : a > b ? 1 : 0;
}

export function compareFolders(a: MergedFolder, b: MergedFolder): number {
  if (a.folder.sort_order !== b.folder.sort_order) {
    return a.folder.sort_order - b.folder.sort_order;
  }
  return compareDisplayNames(a.folder.name, b.folder.name);
}

export function compareConnections(a: MergedConnection, b: MergedConnection): number {
  if (a.connection.is_priority !== b.connection.is_priority) {
    return a.connection.is_priority ? -1 : 1;
  }
  return compareDisplayNames(a.connection.name, b.connection.name);
}
