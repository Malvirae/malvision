export interface SegmentOption<T extends string> {
  value: T;
  label: string;
}

export function SegmentedControl<T extends string>({
  value,
  options,
  onChange,
}: {
  value: T;
  options: SegmentOption<T>[];
  onChange: (next: T) => void;
}) {
  return (
    <div className="inline-flex items-center rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] p-0.5 gap-0.5">
      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            onClick={() => onChange(opt.value)}
            className={`motion-fast px-2.5 py-1 rounded text-[11px] font-medium cursor-pointer whitespace-nowrap ${
              active
                ? "bg-[var(--accent)] text-white shadow-xs border border-transparent"
                : "text-[var(--text-secondary)] hover:text-[var(--text-primary)] border border-transparent"
            }`}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}
