import type { LucideIcon } from "lucide-react";
import { AlertTriangle, CheckCircle2, Info, OctagonAlert } from "lucide-react";
import type { ReactNode } from "react";

import type { HelpTopicId } from "@/i18n/help/topics";
import { cn } from "@/lib/cn";

import { HelpHint } from "./HelpHint";

export type Tone = "neutral" | "accent" | "success" | "warning" | "danger";

interface PanelProps {
  title?: ReactNode;
  subtitle?: ReactNode;
  /** A help topic explaining the whole panel, shown beside its title. */
  help?: HelpTopicId;
  actions?: ReactNode;
  children: ReactNode;
  className?: string;
  bodyClassName?: string;
}

export function Panel({
  title,
  subtitle,
  help,
  actions,
  children,
  className,
  bodyClassName,
}: PanelProps) {
  return (
    <section className={cn("panel", className)}>
      {(title || actions) && (
        <header className="panel-head">
          <div className="min-w-0">
            {title && (
              <div className="flex items-center gap-1.5">
                <h3 className="text-[length:var(--text-md)] font-semibold">{title}</h3>
                {help && (
                  <HelpHint topic={help} about={typeof title === "string" ? title : undefined} />
                )}
              </div>
            )}
            {subtitle && (
              <p className="mt-0.5 text-[length:var(--text-xs)] text-fg-3">{subtitle}</p>
            )}
          </div>
          {actions && <div className="flex shrink-0 items-center gap-1.5">{actions}</div>}
        </header>
      )}
      <div className={cn("panel-body", bodyClassName)}>{children}</div>
    </section>
  );
}

interface FieldProps {
  label: ReactNode;
  hint?: ReactNode;
  /** A help topic explaining this field, shown beside its label. */
  help?: HelpTopicId;
  htmlFor?: string;
  children: ReactNode;
  className?: string;
}

export function Field({ label, hint, help, htmlFor, children, className }: FieldProps) {
  return (
    <div className={cn("flex min-w-0 flex-col gap-1", className)}>
      <div className="flex items-center gap-1.5">
        <label htmlFor={htmlFor} className="eyebrow">
          {label}
        </label>
        {help && <HelpHint topic={help} about={typeof label === "string" ? label : undefined} />}
      </div>
      {children}
      {hint && <p className="text-[length:var(--text-xs)] text-fg-3">{hint}</p>}
    </div>
  );
}

const CALLOUT_ICON: Record<Exclude<Tone, "neutral" | "accent">, LucideIcon> = {
  success: CheckCircle2,
  warning: AlertTriangle,
  danger: OctagonAlert,
};

const TONE_CLASS: Record<Tone, string> = {
  neutral: "border-line bg-surface-2 text-fg-2",
  accent: "border-accent-line bg-accent-soft text-fg",
  success: "border-success/40 bg-success-soft text-fg",
  warning: "border-warning/40 bg-warning-soft text-fg",
  danger: "border-danger/40 bg-danger-soft text-fg",
};

const TONE_TEXT: Record<Tone, string> = {
  neutral: "text-fg-3",
  accent: "text-accent",
  success: "text-success",
  warning: "text-warning",
  danger: "text-danger",
};

export function Callout({ tone = "neutral", children }: { tone?: Tone; children: ReactNode }) {
  const Icon = tone === "neutral" || tone === "accent" ? Info : CALLOUT_ICON[tone];
  return (
    <div
      role={tone === "danger" ? "alert" : "note"}
      className={cn(
        "flex items-start gap-2 rounded-[var(--radius-sm)] border px-3 py-2 text-[length:var(--text-sm)]",
        TONE_CLASS[tone],
      )}
    >
      <Icon className={cn("mt-0.5 size-3.5 shrink-0", TONE_TEXT[tone])} aria-hidden />
      <div className="min-w-0 selectable">{children}</div>
    </div>
  );
}

interface EmptyStateProps {
  icon: LucideIcon;
  title: ReactNode;
  text?: ReactNode;
  action?: ReactNode;
}

export function EmptyState({ icon: Icon, title, text, action }: EmptyStateProps) {
  return (
    <div className="flex flex-col items-center gap-2 px-6 py-10 text-center">
      <span className="grid size-10 place-items-center rounded-full border border-line text-fg-3">
        <Icon className="size-4.5" aria-hidden />
      </span>
      <p className="font-semibold">{title}</p>
      {text && <p className="max-w-[46ch] text-[length:var(--text-sm)] text-fg-3">{text}</p>}
      {action && <div className="mt-2">{action}</div>}
    </div>
  );
}

interface StatProps {
  label: ReactNode;
  value: ReactNode;
  tone?: Tone;
  hint?: string;
  help?: HelpTopicId;
}

export function Stat({ label, value, tone = "neutral", hint, help }: StatProps) {
  return (
    <div
      title={hint}
      className="flex min-w-0 flex-col gap-0.5 border-l-2 border-line py-0.5 pl-3"
      data-tone={tone}
    >
      <span className="eyebrow flex items-center gap-1.5">
        <span className="truncate">{label}</span>
        {help && <HelpHint topic={help} about={typeof label === "string" ? label : undefined} />}
      </span>
      <span
        className={cn(
          "num truncate text-[length:var(--text-lg)] font-medium",
          tone === "neutral" ? "text-fg" : TONE_TEXT[tone],
        )}
      >
        {value}
      </span>
    </div>
  );
}

export function StatRow({ children }: { children: ReactNode }) {
  return (
    <div className="grid grid-cols-[repeat(auto-fit,minmax(130px,1fr))] gap-3">{children}</div>
  );
}

export function Badge({ tone = "neutral", children }: { tone?: Tone; children: ReactNode }) {
  return <span className={cn("badge", tone !== "neutral" && `badge-${tone}`)}>{children}</span>;
}

export function ProgressBar({ value, label }: { value: number | null; label: string }) {
  return (
    <div
      className="progress-track"
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={value === null ? undefined : Math.round(value)}
    >
      {value === null ? (
        <div className="progress-indeterminate" />
      ) : (
        <div className="progress-fill" style={{ width: `${value}%` }} />
      )}
    </div>
  );
}
