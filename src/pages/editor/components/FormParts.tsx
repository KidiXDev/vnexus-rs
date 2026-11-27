import { ImagePlus, Trash2, type LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { CoverImage } from '@/components/CoverImage';
import { Button } from '@/components/ui/button';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Skeleton } from '@/components/ui/skeleton';
import { Switch } from '@/components/ui/switch';
import { cn } from '@/lib/utils';
import { SettingRow } from '@/pages/settings/components/SettingsSection';
import type { GameInput } from '@/types/models';

import { TokenInput } from './TokenInput';

export type SetField = <K extends keyof GameInput>(
  key: K,
  next: GameInput[K]
) => void;

export const panel = 'rounded-xl border border-border/60 bg-card';

export function focus(id: string) {
  return () => document.querySelector<HTMLElement>(`#${id}`)?.focus();
}

export function pathParts(path: string | null) {
  return path?.split(/[\\/]/u).filter(Boolean) ?? [];
}

export function folderName(path: string | null) {
  return pathParts(path).at(-2) ?? '';
}

export function VndbField({
  loading,
  className,
  children
}: {
  loading: boolean;
  className?: string;
  children: ReactNode;
}) {
  return (
    <div className="relative" aria-busy={loading || undefined}>
      {children}
      {loading && (
        <Skeleton
          className={cn(
            'absolute inset-0 animate-in duration-200 fade-in',
            className
          )}
        />
      )}
    </div>
  );
}

export function RequiredMark() {
  return (
    <span aria-hidden className="text-destructive">
      *
    </span>
  );
}

export function FormSection({
  icon: Icon,
  title,
  description,
  children
}: {
  icon: LucideIcon;
  title: string;
  description: string;
  children: ReactNode;
}) {
  return (
    <section className={panel}>
      <header className="flex items-center gap-3 border-b border-border/60 px-6 py-4">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-primary/10 text-primary">
          <Icon className="size-4.5" />
        </span>
        <div className="min-w-0">
          <h2 className="font-semibold">{title}</h2>
          <p className="text-sm text-pretty text-muted-foreground">
            {description}
          </p>
        </div>
      </header>
      <FieldGroup className="p-6">{children}</FieldGroup>
    </section>
  );
}

export function CoverPicker({
  title,
  cover320,
  cover640,
  disabled,
  onChoose,
  onRemove
}: {
  title: string;
  cover320: string | null;
  cover640: string | null;
  disabled: boolean;
  onChoose: () => void;
  onRemove: () => void;
}) {
  if (!cover320)
    return (
      <button
        type="button"
        disabled={disabled}
        onClick={onChoose}
        className="group flex aspect-2/3 w-full flex-col items-center justify-center gap-3 rounded-xl border-2 border-dashed border-border/70 bg-muted/20 p-6 text-center text-muted-foreground transition-colors hover:border-primary/60 hover:bg-primary/5 hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
      >
        <ImagePlus className="size-7 text-primary" />
        <span>
          <strong className="block text-sm font-medium">
            Choose Cover Art
          </strong>
          <small className="mt-1 block text-xs">Recommended: 2:3 ratio</small>
        </span>
      </button>
    );

  return (
    <div className="group relative aspect-2/3 w-full overflow-hidden rounded-xl bg-muted/30 shadow-lg ring-1 shadow-black/40 ring-border/60">
      <CoverImage
        title={title || 'Game'}
        cover320={cover320}
        cover640={cover640}
        eager
        displayWidth={272}
        className="h-full w-full object-cover"
      />
      <div className="absolute inset-x-0 bottom-0 flex gap-2 bg-linear-to-t from-black/80 to-transparent p-3 pt-10 opacity-0 transition-opacity duration-200 group-focus-within:opacity-100 group-hover:opacity-100">
        <Button
          type="button"
          size="sm"
          variant="secondary"
          className="flex-1"
          disabled={disabled}
          onClick={onChoose}
        >
          <ImagePlus />
          Change
        </Button>
        <Button
          type="button"
          size="icon-sm"
          variant="destructive"
          disabled={disabled}
          onClick={onRemove}
          aria-label="Remove cover"
        >
          <Trash2 />
        </Button>
      </div>
    </div>
  );
}

export function LaunchOptionFields({
  value,
  set
}: {
  value: GameInput;
  set: SetField;
}) {
  return (
    <>
      <FieldGroup className="grid items-start md:grid-cols-2">
        <TokenInput
          label="Launch Arguments"
          values={value.launchArguments}
          placeholder="e.g. -fullscreen"
          onChange={(items) => set('launchArguments', items)}
        />
        <Field>
          <FieldLabel htmlFor="game-walkthrough">Walkthrough Link</FieldLabel>
          <Input
            id="game-walkthrough"
            inputMode="url"
            value={value.walkthroughUrl ?? ''}
            onChange={(event) =>
              set('walkthroughUrl', event.target.value || null)
            }
            placeholder="Automatic (Seiya Saiga)"
          />
        </Field>
      </FieldGroup>
      <SettingRow id="game-japanese-locale" title="Use Japanese Locale">
        <Switch
          id="game-japanese-locale"
          checked={value.launchInJapanese}
          onCheckedChange={(checked) => set('launchInJapanese', checked)}
        />
      </SettingRow>
    </>
  );
}

export function DiscordFields({
  value,
  set
}: {
  value: GameInput;
  set: SetField;
}) {
  return (
    <>
      <SettingRow id="discord-disabled" title="Hide This Game">
        <Switch
          id="discord-disabled"
          checked={value.discordDisabled}
          onCheckedChange={(checked) => set('discordDisabled', checked)}
        />
      </SettingRow>
      <SettingRow id="discord-hide-cover" title="Hide Cover Art">
        <Switch
          id="discord-hide-cover"
          checked={value.discordHideCover}
          disabled={value.discordDisabled}
          onCheckedChange={(checked) => set('discordHideCover', checked)}
        />
      </SettingRow>
    </>
  );
}
