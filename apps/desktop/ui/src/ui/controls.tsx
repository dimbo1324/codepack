import type { LucideIcon } from "lucide-react";
import { FolderOpen, Search, X } from "lucide-react";
import { type KeyboardEvent, type ReactNode, useId, useRef } from "react";

import type { HelpTopicId } from "@/i18n/help/topics";
import { cn } from "@/lib/cn";

import { HelpHint } from "./HelpHint";

interface SwitchProps {
  label: ReactNode;
  hint?: ReactNode;
  help?: HelpTopicId;
  checked: boolean;
  disabled?: boolean;
  onChange(checked: boolean): void;
}

export function Switch({ label, hint, help, checked, disabled, onChange }: SwitchProps) {
  const id = useId();
  return (
    <div className={cn("flex items-start gap-3", disabled && "opacity-55")}>
      <button
        id={id}
        type="button"
        role="switch"
        aria-checked={checked}
        disabled={disabled}
        onClick={() => onChange(!checked)}
        className={cn(
          "relative mt-0.5 h-[18px] w-[32px] shrink-0 rounded-[var(--radius-xs)] border transition-colors",
          checked ? "border-accent bg-accent" : "border-line-strong bg-surface-3",
        )}
      >
        <span
          className={cn(
            "absolute top-[2px] h-[12px] w-[12px] rounded-[2px] transition-[left,background-color]",
            checked ? "left-[16px] bg-on-accent" : "left-[2px] bg-fg-3",
          )}
        />
      </button>
      <label htmlFor={id} className="min-w-0 cursor-pointer">
        <span className="block text-[length:var(--text-sm)] font-medium">{label}</span>
        {hint && <span className="block text-[length:var(--text-xs)] text-fg-3">{hint}</span>}
      </label>
      {help && (
        <HelpHint
          topic={help}
          about={typeof label === "string" ? label : undefined}
          className="mt-0.5"
        />
      )}
    </div>
  );
}

export interface SegmentOption<T extends string> {
  value: T;
  label: ReactNode;
  hint?: string;
  icon?: LucideIcon;
  disabled?: boolean;
}

interface SegmentedProps<T extends string> {
  label: string;
  options: ReadonlyArray<SegmentOption<T>>;
  value: T;
  onChange(value: T): void;
  size?: "sm" | "md";
  showHint?: boolean;
  disabled?: boolean;
}

/** A radio group drawn as a segmented bar. Arrow keys move between enabled options. */
export function Segmented<T extends string>({
  label,
  options,
  value,
  onChange,
  size = "md",
  showHint = false,
  disabled = false,
}: SegmentedProps<T>) {
  const refs = useRef<Array<HTMLButtonElement | null>>([]);
  const enabled = options.filter((option) => !option.disabled);
  const current = options.find((option) => option.value === value);

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key !== "ArrowRight" && event.key !== "ArrowLeft") return;
    event.preventDefault();
    const position = enabled.findIndex((option) => option.value === value);
    const step = event.key === "ArrowRight" ? 1 : -1;
    const next = enabled[(position + step + enabled.length) % enabled.length];
    if (!next) return;
    onChange(next.value);
    refs.current[options.indexOf(next)]?.focus();
  };

  return (
    <div className="flex min-w-0 flex-col gap-1">
      <div
        role="radiogroup"
        aria-label={label}
        onKeyDown={onKeyDown}
        className="inline-flex w-fit max-w-full flex-wrap gap-px rounded-[var(--radius-sm)] border border-line bg-line p-px"
      >
        {options.map((option, index) => {
          const selected = option.value === value;
          const Icon = option.icon;
          return (
            <button
              key={option.value}
              ref={(element) => {
                refs.current[index] = element;
              }}
              type="button"
              role="radio"
              aria-checked={selected}
              aria-disabled={option.disabled || disabled || undefined}
              tabIndex={selected ? 0 : -1}
              title={option.hint}
              disabled={option.disabled || disabled}
              onClick={() => onChange(option.value)}
              className={cn(
                "inline-flex items-center gap-1.5 rounded-[calc(var(--radius-sm)-1px)] font-medium transition-colors",
                size === "sm"
                  ? "h-6 px-2 text-[length:var(--text-xs)]"
                  : "h-7 px-3 text-[length:var(--text-sm)]",
                selected
                  ? "bg-accent text-on-accent"
                  : "bg-surface-2 text-fg-2 hover:bg-surface-3 hover:text-fg",
                (option.disabled || disabled) && "cursor-not-allowed opacity-45 hover:bg-surface-2",
              )}
            >
              {Icon && <Icon className="size-3.5" aria-hidden />}
              {option.label}
            </button>
          );
        })}
      </div>
      {showHint && current?.hint && (
        <p className="text-[length:var(--text-xs)] text-fg-3">{current.hint}</p>
      )}
    </div>
  );
}

interface SearchInputProps {
  value: string;
  placeholder: string;
  onChange(value: string): void;
  clearLabel: string;
}

export function SearchInput({ value, placeholder, onChange, clearLabel }: SearchInputProps) {
  return (
    <div className="relative min-w-[200px] flex-1">
      <Search
        className="pointer-events-none absolute top-1/2 left-2.5 size-3.5 -translate-y-1/2 text-fg-3"
        aria-hidden
      />
      <input
        type="search"
        className="input pr-7 pl-8"
        value={value}
        placeholder={placeholder}
        aria-label={placeholder}
        onChange={(event) => onChange(event.target.value)}
      />
      {value && (
        <button
          type="button"
          aria-label={clearLabel}
          title={clearLabel}
          onClick={() => onChange("")}
          className="absolute top-1/2 right-1.5 grid size-5 -translate-y-1/2 place-items-center rounded text-fg-3 hover:text-fg"
        >
          <X className="size-3" aria-hidden />
        </button>
      )}
    </div>
  );
}

interface PathFieldProps {
  label: string;
  help?: HelpTopicId;
  path: string | null;
  placeholder: string;
  changeLabel: string;
  onChange(): void;
  resetLabel?: string;
  onReset?: () => void;
  note?: ReactNode;
  disabled?: boolean;
}

export function PathField({
  label,
  help,
  path,
  placeholder,
  changeLabel,
  onChange,
  resetLabel,
  onReset,
  note,
  disabled,
}: PathFieldProps) {
  return (
    <div className="flex min-w-0 flex-col gap-1">
      <span className="eyebrow flex items-center gap-1.5">
        {label}
        {help && <HelpHint topic={help} about={label} />}
      </span>
      <div className="flex min-w-0 items-center gap-2 rounded-[var(--radius-sm)] border border-line bg-surface-2 py-1 pr-1 pl-2.5">
        <FolderOpen className="size-3.5 shrink-0 text-fg-3" aria-hidden />
        <span
          className={cn(
            "num selectable min-w-0 flex-1 truncate text-[length:var(--text-xs)]",
            !path && "text-fg-3",
          )}
          title={path ?? undefined}
          data-testid={`path-${label}`}
        >
          {path ?? placeholder}
        </span>
        {onReset && resetLabel && (
          <button
            type="button"
            className="btn btn-ghost btn-sm"
            onClick={onReset}
            disabled={disabled}
          >
            {resetLabel}
          </button>
        )}
        <button type="button" className="btn btn-sm" onClick={onChange} disabled={disabled}>
          {changeLabel}
        </button>
      </div>
      {note && <p className="text-[length:var(--text-xs)] text-fg-3">{note}</p>}
    </div>
  );
}
