interface ToggleSwitchProps {
  checked: boolean;
  onChange: (next: boolean) => void;
  disabled?: boolean;
  ariaLabel?: string;
}

export function ToggleSwitch({
  checked,
  onChange,
  disabled = false,
  ariaLabel,
}: ToggleSwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={ariaLabel}
      disabled={disabled}
      onClick={() => {
        if (!disabled) onChange(!checked);
      }}
      className={`motion-fast relative inline-flex h-[22px] w-10 shrink-0 items-center rounded-full border p-0.5 transition-[background-color,border-color,box-shadow] duration-200 ${
        disabled ? "opacity-45 cursor-not-allowed" : "cursor-pointer"
      } ${
        checked
          ? "bg-gradient-to-r from-[#6366F1] to-[#818CF8] border-white/25 shadow-[inset_0_1px_0_rgba(255,255,255,0.35),0_0_14px_rgba(99,102,241,0.45)]"
          : "bg-[var(--bg-input)] border-[var(--border-strong)] shadow-[inset_0_1px_2px_rgba(0,0,0,0.22)]"
      }`}
    >
      <span
        className={`inline-block h-4 w-4 rounded-full bg-white shadow-[0_2px_6px_rgba(0,0,0,0.35)] transition-transform duration-200 ease-[cubic-bezier(0.34,1.56,0.64,1)] ${
          checked ? "translate-x-[18px]" : "translate-x-0"
        }`}
      />
    </button>
  );
}
