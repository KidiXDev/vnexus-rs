import type { ComponentProps, ReactNode } from 'react';

import { TitledCard } from '@/components/TitledCard';
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldGroup,
  FieldLabel
} from '@/components/ui/field';

export function SettingsSection({
  children,
  ...props
}: Omit<ComponentProps<typeof TitledCard>, 'contentClassName'>) {
  return (
    <TitledCard {...props}>
      <FieldGroup>{children}</FieldGroup>
    </TitledCard>
  );
}

export function SettingRow({
  id,
  title,
  description,
  children
}: {
  id: string;
  title: string;
  description?: string;
  children: ReactNode;
}) {
  return (
    <Field orientation="horizontal">
      <FieldContent className={description ? undefined : 'self-center'}>
        <FieldLabel htmlFor={id}>{title}</FieldLabel>
        {description && <FieldDescription>{description}</FieldDescription>}
      </FieldContent>
      {children}
    </Field>
  );
}
