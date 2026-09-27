import type { ReactNode } from 'react';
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
import { cn } from '@/lib/utils';

export function NumberInput({
  id,
  value,
  min,
  max,
  step,
  suffix,
  fallback = 0,
  label,
  disabled,
  className,
  onChange
}: {
  id?: string;
  label?: string;
  disabled?: boolean;
  value: number;
  min?: number;
  max?: number;
  step?: number;
  suffix?: string;
  fallback?: number;
  className?: string;
  onChange: (value: number) => void;
}) {
  return (
    <InputGroup className={cn('w-28 shrink-0', className)}>
      <InputGroupInput
        id={id}
        aria-label={label}
        disabled={disabled}
        type="number"
        inputMode="decimal"
        min={min}
        max={max}
        step={step}
        value={value}
        className="tabular-nums"
        onChange={(event) => {
          const next = Number(event.target.value);
          onChange(Number.isFinite(next) ? next : fallback);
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
