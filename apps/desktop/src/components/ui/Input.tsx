import { forwardRef, type InputHTMLAttributes, type TextareaHTMLAttributes } from "react";

interface InputProps extends InputHTMLAttributes<HTMLInputElement> {
  label?: string;
  mono?: boolean;
}

export const Input = forwardRef<HTMLInputElement, InputProps>(function Input(
  { label, mono = false, className = "", ...rest },
  ref,
) {
  return (
    <label className="flex flex-col gap-1 text-xs">
      {label && (
        <span className="font-medium text-[var(--text-secondary)]">{label}</span>
      )}
      <input
        ref={ref}
        {...rest}
        className={`motion-fast h-8 px-2.5 rounded-lg glass-input text-[13px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none ${mono ? "font-mono-code" : ""} ${className}`}
      />
    </label>
  );
});

interface TextAreaProps extends TextareaHTMLAttributes<HTMLTextAreaElement> {
  label?: string;
}

export function TextArea({ label, className = "", ...rest }: TextAreaProps) {
  return (
    <label className="flex flex-col gap-1 text-xs">
      {label && (
        <span className="font-medium text-[var(--text-secondary)]">{label}</span>
      )}
      <textarea
        {...rest}
        className={`motion-fast p-2.5 rounded-lg glass-input text-[13px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none resize-y ${className}`}
      />
    </label>
  );
}
