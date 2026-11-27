import { useEffect, useRef, useState, type ReactNode } from 'react';

import { Field, FieldLabel } from '@/components/ui/field';
import {
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
  InputGroupText
} from '@/components/ui/input-group';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue
} from '@/components/ui/select';
import { Slider } from '@/components/ui/slider';
import { cn } from '@/lib/utils';

function decimalsOf(step: number): number {
  return String(step).split('.')[1]?.length ?? 0;
}

export function clampToStep(
  value: number,
  { min, max, step }: { min?: number; max?: number; step?: number }
): number {
  const bounded = Math.min(max ?? Infinity, Math.max(min ?? -Infinity, value));
  return step ? Number(bounded.toFixed(decimalsOf(step))) : bounded;
}

function sanitizeNumber(text: string, allowDecimal: boolean): string {
  const digits = text.replace(allowDecimal ? /[^\d.]/gu : /\D/gu, '');
  if (!allowDecimal) return digits;
  const [whole, ...fraction] = digits.split('.');
  return fraction.length > 0 ? `${whole}.${fraction.join('')}` : whole;
}

export function NumberInput({
  id,
  value,
  min,
  max,
  step = 1,
  suffix,
  fallback,
  label,
  disabled,
  focusOnMount,
  className,
  onBlur,
  onChange
}: {
  id?: string;
  label?: string;
  disabled?: boolean;
  focusOnMount?: boolean;
  value: number;
  min?: number;
  max?: number;
  step?: number;
  suffix?: string;
  fallback?: number;
  className?: string;
  onBlur?: () => void;
  onChange: (value: number) => void;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (focusOnMount) input.current?.focus();
  }, [focusOnMount]);
  const allowDecimal = !Number.isInteger(step);
  const limits = { min, max, step };
  const inRange = (next: number) =>
    next >= (min ?? -Infinity) && next <= (max ?? Infinity);

  const commit = () => {
    if (draft !== null) {
      const parsed = Number(draft);
      const next =
        draft === '' || !Number.isFinite(parsed)
          ? (fallback ?? min ?? value)
          : parsed;
      onChange(clampToStep(next, limits));
    }
    setDraft(null);
  };

  return (
    <InputGroup className={cn('w-28 shrink-0', className)}>
      <InputGroupInput
        id={id}
        aria-label={label}
        ref={input}
        disabled={disabled}
        type="text"
        inputMode={allowDecimal ? 'decimal' : 'numeric'}
        autoComplete="off"
        value={draft ?? String(value)}
        className="tabular-nums"
        onChange={(event) => {
          const text = sanitizeNumber(event.target.value, allowDecimal);
          setDraft(text);
          const parsed = Number(text);
          if (text !== '' && Number.isFinite(parsed) && inRange(parsed))
            onChange(parsed);
        }}
        onKeyDown={(event) => {
          if (event.key === 'Enter') event.currentTarget.blur();
          if (event.key === 'ArrowUp' || event.key === 'ArrowDown') {
            event.preventDefault();
            const delta = event.key === 'ArrowUp' ? step : -step;
            setDraft(null);
            onChange(clampToStep(value + delta, limits));
          }
        }}
        onBlur={() => {
          commit();
          onBlur?.();
        }}
      />
      {suffix && (
        <InputGroupAddon align="inline-end">
          <InputGroupText>{suffix}</InputGroupText>
        </InputGroupAddon>
      )}
    </InputGroup>
  );
}

export function SliderField({
  id,
  label,
  description,
  value,
  min,
  max,
  step,
  inputMax,
  onChange
}: {
  id: string;
  label: string;
  description?: string;
  value: number;
  min: number;
  max: number;
  step: number;
  inputMax?: number;
  onChange: (value: number) => void;
}) {
  const [editing, setEditing] = useState(false);
  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-start justify-between gap-4">
        <div className="flex min-w-0 flex-col gap-1">
          <label htmlFor={id} className="text-sm font-medium">
            {label}
          </label>
          {description && (
            <p className="text-sm text-muted-foreground">{description}</p>
          )}
        </div>
        {editing ? (
          <NumberInput
            id={`${id}-value`}
            label={label}
            focusOnMount
            value={value}
            min={min}
            max={inputMax ?? max}
            step={step}
            className="h-7 w-24"
            onChange={onChange}
            onBlur={() => setEditing(false)}
          />
        ) : (
          <button
            type="button"
            title="Click to enter a value"
            onClick={() => setEditing(true)}
            className="h-7 min-w-14 rounded-md border border-transparent px-2 text-right font-mono text-sm tabular-nums transition-colors hover:border-border hover:bg-muted/50"
          >
            {value}
          </button>
        )}
      </div>
      <Slider
        id={id}
        aria-label={label}
        value={[Math.min(value, max)]}
        min={min}
        max={max}
        step={step}
        onValueChange={(next) => {
          const raw = Array.isArray(next) ? next[0] : next;
          onChange(clampToStep(raw, { min, max, step }));
        }}
      />
    </div>
  );
}

export function ColorInput({
  id,
  value,
  label,
  onChange
}: {
  id?: string;
  value: string;
  label: string;
  onChange: (value: string) => void;
}) {
  return (
    <label
      htmlFor={id}
      className="relative flex h-9 w-28 shrink-0 cursor-pointer items-center gap-2 rounded-md border border-input px-2 shadow-xs transition-[color,box-shadow] focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50 dark:bg-input/30"
    >
      <span
        aria-hidden="true"
        className="size-5 shrink-0 rounded-sm ring-1 ring-foreground/15"
        style={{ backgroundColor: value }}
      />
      <span className="font-mono text-xs text-muted-foreground uppercase">
        {value}
      </span>
      <input
        id={id}
        type="color"
        aria-label={label}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className="absolute inset-0 size-full cursor-pointer opacity-0"
      />
    </label>
  );
}

export function OptionSelect<T extends string>({
  id,
  value,
  options,
  label,
  disabled,
  className,
  onChange
}: {
  id?: string;
  label?: string;
  disabled?: boolean;
  value: T;
  options: ReadonlyArray<readonly [T, string]>;
  className?: string;
  onChange: (value: T) => void;
}) {
  return (
    <Select
      value={value}
      disabled={disabled}
      onValueChange={(next) => {
        if (next) onChange(next as T);
      }}
    >
      <SelectTrigger
        id={id}
        aria-label={label}
        className={cn('w-45', className)}
      >
        <SelectValue>
          {options.find(([option]) => option === value)?.[1] ?? value}
        </SelectValue>
      </SelectTrigger>
      <SelectContent>
        {options.map(([option, optionLabel]) => (
          <SelectItem key={option} value={option}>
            {optionLabel}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}

export function StackedField({
  id,
  label,
  className,
  children
}: {
  id: string;
  label: string;
  className?: string;
  children: ReactNode;
}) {
  return (
    <Field className={cn('gap-2', className)}>
      <FieldLabel htmlFor={id}>{label}</FieldLabel>
      {children}
    </Field>
  );
}

export function EmptyList({ children }: { children: ReactNode }) {
  return (
    <p className="rounded-lg border border-dashed border-border/60 px-4 py-6 text-center text-sm text-muted-foreground">
      {children}
    </p>
  );
}
