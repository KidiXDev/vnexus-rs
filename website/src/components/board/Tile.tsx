import type { CSSProperties, ReactNode } from 'react';

interface TileProps {
  title: string;
  description: string;
  row: number;
  note?: string;
  className?: string;
  children: ReactNode;
}

export function Tile({ title, description, row, note, className = '', children }: TileProps) {
  return (
    <article
      style={{ '--row': row } as CSSProperties}
      className={`tile panel flex flex-col p-5 sm:p-6 ${className}`}
    >
      <h3 className="text-lg font-semibold tracking-tight text-foreground">{title}</h3>
      <p className="mt-1 max-w-prose text-sm leading-relaxed text-muted-foreground">
        {description}
      </p>
      <div className="mt-5 flex flex-1 flex-col">{children}</div>
      {note ? <p className="mt-4 text-xs text-muted-foreground">{note}</p> : null}
    </article>
  );
}

export function Toggle({
  pressed,
  onClick,
  children,
}: {
  pressed: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-pressed={pressed}
      onClick={onClick}
      className={`inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-xs font-medium transition-colors ${
        pressed
          ? 'border-primary/50 bg-accent text-accent-foreground'
          : 'border-border-strong text-muted-foreground hover:text-foreground'
      }`}
    >
      {children}
    </button>
  );
}

export function Segmented<T extends string>({
  label,
  options,
  value,
  onChange,
}: {
  label: string;
  options: readonly { value: T; label: string }[];
  value: T;
  onChange: (value: T) => void;
}) {
  return (
    <div role="radiogroup" aria-label={label} className="inline-flex rounded-lg bg-panel-raised p-0.5">
      {options.map((option) => {
        const checked = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            role="radio"
            aria-checked={checked}
            onClick={() => onChange(option.value)}
            className={`rounded-md px-2.5 py-1 text-xs font-medium transition-colors ${
              checked ? 'bg-panel text-foreground shadow-sm' : 'text-muted-foreground hover:text-foreground'
            }`}
          >
            {option.label}
          </button>
        );
      })}
    </div>
  );
}
