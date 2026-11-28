import { Radio as RadioPrimitive } from '@base-ui/react/radio';
import { RadioGroup as RadioGroupPrimitive } from '@base-ui/react/radio-group';
import type { LucideIcon } from 'lucide-react';
import type { ComponentProps, ReactNode } from 'react';

import { TitledCard } from '@/components/TitledCard';
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldGroup,
  FieldLabel
} from '@/components/ui/field';
import { cn } from '@/lib/utils';

export function SettingsSection({
  divided = false,
  className,
  headerClassName,
  children,
  ...props
}: Omit<ComponentProps<typeof TitledCard>, 'contentClassName'> & {
  divided?: boolean;
}) {
  return (
    <TitledCard
      {...props}
      className={cn(divided && 'gap-0', className)}
      headerClassName={cn(
        divided && 'border-b border-border/40 pb-5',
        headerClassName
      )}
    >
      <FieldGroup
        className={cn(
          divided &&
            'gap-0 divide-y divide-border/30 [&>[data-slot=field]]:py-4 [&>[data-slot=field]:last-child]:pb-0'
        )}
      >
        {children}
      </FieldGroup>
    </TitledCard>
  );
}

export function SettingRow({
  id,
  title,
  description,
  icon: Icon,
  children
}: {
  id: string;
  title: string;
  description?: string;
  icon?: LucideIcon;
  children: ReactNode;
}) {
  return (
    <Field
      orientation="horizontal"
      className="flex-wrap items-center justify-between gap-x-4 gap-y-3 has-[>[data-slot=field-content]]:items-center sm:flex-nowrap"
    >
      <FieldContent
        className={cn(
          'min-w-0',
          Icon && 'flex-row items-center gap-3',
          !description && !Icon && 'self-center'
        )}
      >
        {Icon && (
          <span className="grid size-8 shrink-0 place-items-center rounded-lg border border-border/40 bg-muted/40 text-muted-foreground">
            <Icon className="size-4" aria-hidden="true" />
          </span>
        )}
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <FieldLabel id={`${id}-label`} htmlFor={id}>
            {title}
          </FieldLabel>
          {description && <FieldDescription>{description}</FieldDescription>}
        </div>
      </FieldContent>
      <div className="shrink-0">{children}</div>
    </Field>
  );
}

export function SegmentedChoice<T extends string>({
  id,
  value,
  options,
  onChange
}: {
  id: string;
  value: T;
  options: ReadonlyArray<readonly [T, string]>;
  onChange: (value: T) => void;
}) {
  return (
    <RadioGroupPrimitive
      id={id}
      aria-labelledby={`${id}-label`}
      value={value}
      onValueChange={(next) => {
        if (typeof next === 'string') onChange(next as T);
      }}
      className="inline-flex shrink-0 items-center rounded-lg border border-border/40 bg-muted/40 p-1"
    >
      {options.map(([optionValue, label]) => (
        <RadioPrimitive.Root
          key={optionValue}
          value={optionValue}
          className="inline-flex h-7 items-center justify-center rounded-md px-3 text-xs font-medium whitespace-nowrap text-muted-foreground transition-all outline-none hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 data-checked:bg-background data-checked:text-foreground data-checked:shadow-xs dark:data-checked:bg-primary/20 dark:data-checked:text-accent-foreground dark:data-checked:ring-1 dark:data-checked:ring-primary/35"
        >
          {label}
        </RadioPrimitive.Root>
      ))}
    </RadioGroupPrimitive>
  );
}
