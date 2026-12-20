import type { ReactNode } from "react";

interface PatchNotesViewProps {
  markdown: string;
}

type Block =
  | { kind: "heading"; level: 2 | 3; text: string }
  | { kind: "list"; items: { text: string; nested: boolean }[] }
  | { kind: "paragraph"; text: string };

function parseMarkdownBlocks(raw: string): Block[] {
  const lines = raw.replace(/\r\n/g, "\n").split("\n");
  const blocks: Block[] = [];
  let listBuffer: { text: string; nested: boolean }[] = [];

  const flushList = () => {
    if (listBuffer.length > 0) {
      blocks.push({ kind: "list", items: listBuffer });
      listBuffer = [];
    }
  };

  for (const rawLine of lines) {
    const trimmed = rawLine.trim();
    if (!trimmed) {
      flushList();
      continue;
    }

    // Ignore H1 title (already displayed in the modal header)
    if (/^#\s+/.test(trimmed)) {
      flushList();
      continue;
    }

    const h2 = trimmed.match(/^##\s+(.*)$/);
    if (h2) {
      flushList();
      blocks.push({ kind: "heading", level: 2, text: h2[1].trim() });
      continue;
    }

    const h3 = trimmed.match(/^###\s+(.*)$/);
    if (h3) {
      flushList();
      blocks.push({ kind: "heading", level: 3, text: h3[1].trim() });
      continue;
    }

    const bullet = rawLine.match(/^(\s*)[-*]\s+(.*)$/);
    if (bullet) {
      listBuffer.push({ nested: bullet[1].length >= 2, text: bullet[2].trim() });
      continue;
    }

    flushList();
    blocks.push({ kind: "paragraph", text: trimmed });
  }
  flushList();
  return blocks;
}

function headingAccent(text: string): { dot: string; text: string; border: string } {
  const lower = text.toLowerCase();
  if (lower.includes("sécurité") || lower.includes("securite") || lower.includes("fiabilité")) {
    return {
      dot: "bg-amber-400 shadow-[0_0_8px_rgba(251,191,36,0.7)]",
      text: "text-amber-300",
      border: "border-amber-400/25 bg-amber-500/10",
    };
  }
  if (lower.includes("correct") || lower.includes("fix")) {
    return {
      dot: "bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.7)]",
      text: "text-emerald-300",
      border: "border-emerald-400/25 bg-emerald-500/10",
    };
  }
  if (lower.includes("amélior") || lower.includes("interface") || lower.includes("ux")) {
    return {
      dot: "bg-cyan-400 shadow-[0_0_8px_rgba(34,211,238,0.7)]",
      text: "text-cyan-300",
      border: "border-cyan-400/25 bg-cyan-500/10",
    };
  }
  return {
    dot: "bg-indigo-400 shadow-[0_0_8px_rgba(129,140,248,0.75)]",
    text: "text-indigo-300",
    border: "border-indigo-400/25 bg-indigo-500/10",
  };
}

function renderInline(text: string): ReactNode[] {
  const pattern = /(\*\*[^*]+\*\*|`[^`]+`|\*[^*\n]+\*)/g;
  const parts: ReactNode[] = [];
  let lastIndex = 0;
  let match: RegExpExecArray | null;
  let keyIdx = 0;

  while ((match = pattern.exec(text)) !== null) {
    if (match.index > lastIndex) {
      parts.push(text.slice(lastIndex, match.index));
    }
    const token = match[0];
    if (token.startsWith("**") && token.endsWith("**")) {
      parts.push(
        <strong key={keyIdx++} className="font-semibold text-[var(--text-primary)]">
          {token.slice(2, -2)}
        </strong>,
      );
    } else if (token.startsWith("`") && token.endsWith("`")) {
      parts.push(
        <code
          key={keyIdx++}
          className="font-mono-code text-[11px] px-1.5 py-0.5 rounded-md bg-white/10 border border-white/12 text-indigo-200"
        >
          {token.slice(1, -1)}
        </code>,
      );
    } else if (token.startsWith("*") && token.endsWith("*")) {
      parts.push(
        <em key={keyIdx++} className="italic text-[var(--text-secondary)]">
          {token.slice(1, -1)}
        </em>,
      );
    }
    lastIndex = pattern.lastIndex;
  }

  if (lastIndex < text.length) {
    parts.push(text.slice(lastIndex));
  }
  return parts;
}

export function PatchNotesView({ markdown }: PatchNotesViewProps) {
  const blocks = parseMarkdownBlocks(markdown);

  if (blocks.length === 0) {
    return (
      <p className="text-xs text-[var(--text-secondary)] leading-relaxed">
        Améliorations de stabilité, d&apos;ergonomie et de sécurité.
      </p>
    );
  }

  return (
    <div className="flex flex-col gap-3 allow-select">
      {blocks.map((block, idx) => {
        if (block.kind === "heading") {
          const accent = headingAccent(block.text);
          if (block.level === 2) {
            return (
              <div key={idx} className={`flex items-center gap-2 pt-1 ${idx > 0 ? "mt-1" : ""}`}>
                <span
                  className={`inline-flex items-center gap-2 px-2.5 py-1 rounded-full border text-[11px] font-semibold ${accent.border} ${accent.text}`}
                >
                  <span className={`w-1.5 h-1.5 rounded-full shrink-0 ${accent.dot}`} />
                  <span>{block.text}</span>
                </span>
              </div>
            );
          }
          return (
            <h4
              key={idx}
              className="text-xs font-semibold text-[var(--text-primary)] tracking-tight mt-0.5"
            >
              {block.text}
            </h4>
          );
        }

        if (block.kind === "list") {
          return (
            <ul key={idx} className="flex flex-col gap-2">
              {block.items.map((item, i) => (
                <li
                  key={i}
                  className={`flex items-start gap-2.5 text-[12px] leading-relaxed text-[var(--text-secondary)] ${
                    item.nested ? "pl-5" : ""
                  }`}
                >
                  <span
                    className={`mt-[7px] w-1.5 h-1.5 rounded-full shrink-0 ${
                      item.nested
                        ? "bg-emerald-400/75"
                        : "bg-indigo-400 shadow-[0_0_6px_rgba(129,140,248,0.65)]"
                    }`}
                  />
                  <span className="min-w-0 flex-1">{renderInline(item.text)}</span>
                </li>
              ))}
            </ul>
          );
        }

        return (
          <p key={idx} className="text-[12px] leading-relaxed text-[var(--text-secondary)]">
            {renderInline(block.text)}
          </p>
        );
      })}
    </div>
  );
}
