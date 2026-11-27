import {
  Check,
  Database,
  ExternalLink,
  Folder,
  LockIcon,
  Play,
  Radio,
  RefreshCcw,
  ScrollText,
  SearchIcon
} from 'lucide-react';
import { useEffect, useRef } from 'react';

import { PendingLabel } from '@/components/PendingLabel';
import { Button } from '@/components/ui/button';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { Textarea } from '@/components/ui/textarea';
import { api, dialogs } from '@/lib/api';
import { cn } from '@/lib/utils';
import type { GameInput } from '@/types/models';

import { DatePicker } from './DatePicker';
import {
  CoverPicker,
  DiscordFields,
  folderName,
  focus,
  FormSection,
  LaunchOptionFields,
  panel,
  RequiredMark,
  VndbField,
  type SetField
} from './FormParts';
import { TokenInput } from './TokenInput';

export interface SavedCover {
  source: string | null;
  cover320: string | null;
  cover640: string | null;
}

interface ChecklistItem {
  label: string;
  done: boolean;
  required?: boolean;
  onSelect: () => void;
}

function Checklist({ items }: { items: ChecklistItem[] }) {
  const done = items.filter((item) => item.done).length;
  return (
    <section className={cn(panel, 'p-4')}>
      <div className="flex items-baseline justify-between">
        <h2 className="text-sm font-semibold">Checklist</h2>
        <span className="text-xs text-muted-foreground tabular-nums">
          {done} of {items.length}
        </span>
      </div>
      <div className="mt-3 h-1 overflow-hidden rounded-full bg-muted">
        <div
          className="h-full rounded-full bg-primary transition-[width] duration-300 ease-out"
          style={{ width: `${(done / items.length) * 100}%` }}
        />
      </div>
      <ul className="-mx-2 mt-3">
        {items.map((item) => (
          <li key={item.label}>
            <button
              type="button"
              onClick={item.onSelect}
              className="flex w-full items-center gap-2.5 rounded-md px-2 py-1.5 text-left text-sm transition-colors hover:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
            >
              <span
                className={cn(
                  'grid size-4.5 shrink-0 place-items-center rounded-full border',
                  item.done
                    ? 'border-primary bg-primary text-primary-foreground'
                    : 'border-border'
                )}
              >
                {item.done && <Check className="size-3" strokeWidth={3} />}
              </span>
              <span
                className={cn('flex-1', item.done && 'text-muted-foreground')}
              >
                {item.label}
              </span>
              {!item.done && (
                <span className="text-xs text-muted-foreground">
                  {item.required ? 'Required' : 'Optional'}
                </span>
              )}
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}

function VndbBanner({
  vndbId,
  fetching,
  busy,
  editMode,
  onFind,
  onRefresh
}: {
  vndbId: string | null;
  fetching: boolean;
  busy: boolean;
  editMode: boolean;
  onFind: () => void;
  onRefresh: () => void;
}) {
  const refreshes = editMode && vndbId;
  return (
    <div
      id="vndb-banner"
      tabIndex={-1}
      className="flex flex-wrap items-center gap-x-4 gap-y-3 rounded-xl border border-border/60 bg-card px-5 py-4"
    >
      <span
        className={cn(
          'grid size-10 shrink-0 place-items-center rounded-lg',
          vndbId
            ? 'bg-emerald-500/10 text-emerald-400'
            : 'bg-primary/10 text-primary'
        )}
      >
        {vndbId ? (
          <LockIcon className="size-5" />
        ) : (
          <Database className="size-5" />
        )}
      </span>
      <div className="min-w-0 flex-1 basis-60">
        <p className="flex items-center gap-2 font-medium">
          {vndbId ? 'Linked to VNDB' : 'Fill in from VNDB'}
          {vndbId && (
            <button
              type="button"
              onClick={() =>
                void api.openExternalUrl(`https://vndb.org/${vndbId}`)
              }
              className="inline-flex items-center gap-1 rounded-md bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground transition-colors hover:bg-primary hover:text-primary-foreground focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
              aria-label={`Open ${vndbId} on VNDB`}
            >
              {vndbId}
              <ExternalLink className="size-3" />
            </button>
          )}
        </p>
        <p className="mt-0.5 text-sm text-muted-foreground">
          {fetching
            ? 'Fetching metadata from VNDB…'
            : vndbId
              ? 'Title, developer, description and release date follow VNDB.'
              : 'Search VNDB to fill in the title, developer, description, release date and cover.'}
        </p>
      </div>
      <Button
        type="button"
        variant={vndbId ? 'outline' : 'default'}
        onClick={refreshes ? onRefresh : onFind}
        disabled={busy}
      >
        {fetching ? <Spinner /> : refreshes ? <RefreshCcw /> : <SearchIcon />}
        {refreshes
          ? 'Refresh from VNDB'
          : vndbId
            ? 'Change Match'
            : 'Find on VNDB'}
      </Button>
    </div>
  );
}

export function GameForm({
  value,
  savedCover,
  dirty,
  saving,
  fetchingVndb,
  editMode,
  onChange,
  onVndb,
  onRefreshVndb,
  onSubmit,
  onCancel
}: {
  value: GameInput;
  savedCover: SavedCover | null;
  dirty: boolean;
  saving: boolean;
  fetchingVndb: boolean;
  editMode: boolean;
  onChange: (value: GameInput) => void;
  onVndb: (query: string) => void;
  onRefreshVndb: () => void;
  onSubmit: () => void;
  onCancel: () => void;
}) {
  const formRef = useRef<HTMLFormElement>(null);
  const busy = saving || fetchingVndb;
  const vndbLocked = Boolean(value.vndbId) || fetchingVndb;
  const missingRequired = !value.title.trim() || !value.developer.trim();
  const canSave = !busy && !missingRequired;
  const set: SetField = (key, next) => onChange({ ...value, [key]: next });
  const chooseExecutable = async () => {
    const path = await dialogs.executable();
    if (typeof path === 'string') set('executablePath', path);
  };
  const chooseCover = async () => {
    const path = await dialogs.image();
    if (typeof path === 'string') set('coverSource', path);
  };
  const showsSaved =
    savedCover?.source && value.coverSource === savedCover.source;
  const cover320 = showsSaved ? savedCover.cover320 : value.coverSource;
  const cover640 = showsSaved ? savedCover.cover640 : value.coverSource;
  const year = value.releaseDate?.slice(0, 4);
  const findOnVndb = () =>
    onVndb(value.title.trim() || folderName(value.executablePath));
  const checklist: ChecklistItem[] = [
    {
      label: 'Title',
      done: Boolean(value.title.trim()),
      required: true,
      onSelect: focus('game-title')
    },
    {
      label: 'Developer',
      done: Boolean(value.developer.trim()),
      required: true,
      onSelect: focus('game-developer')
    },
    {
      label: 'Cover art',
      done: Boolean(cover320),
      onSelect: () => void chooseCover()
    },
    {
      label: 'Executable',
      done: Boolean(value.executablePath?.trim()),
      onSelect: () => void chooseExecutable()
    },
    {
      label: 'VNDB link',
      done: Boolean(value.vndbId),
      onSelect: value.vndbId ? focus('vndb-banner') : findOnVndb
    }
  ];

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.key.toLowerCase() !== 's')
        return;
      event.preventDefault();
      if (canSave) formRef.current?.requestSubmit();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [canSave]);

  return (
    <form
      ref={formRef}
      onSubmit={(event) => {
        event.preventDefault();
        if (canSave) onSubmit();
      }}
      className="grid items-start gap-6 lg:grid-cols-[16rem_minmax(0,1fr)] xl:grid-cols-[18rem_minmax(0,1fr)]"
    >
      <aside className="lg:self-stretch">
        <div className="flex flex-col gap-4 lg:sticky lg:top-8">
          <div className={cn(panel, 'flex flex-col gap-4 p-4')}>
            <VndbField loading={fetchingVndb} className="rounded-xl">
              <CoverPicker
                title={value.title}
                cover320={cover320}
                cover640={cover640}
                disabled={fetchingVndb}
                onChoose={() => void chooseCover()}
                onRemove={() => set('coverSource', null)}
              />
            </VndbField>
            <div className="min-w-0 px-1">
              <p
                className={cn(
                  'line-clamp-2 font-semibold text-balance',
                  !value.title && 'text-muted-foreground'
                )}
              >
                {value.title || 'Untitled game'}
              </p>
              <p className="mt-0.5 truncate text-sm text-muted-foreground">
                {[value.developer || 'Unknown developer', year]
                  .filter(Boolean)
                  .join(' · ')}
              </p>
            </div>
            <Field>
              <FieldLabel htmlFor="cover-source" className="sr-only">
                Cover image URL
              </FieldLabel>
              <Input
                id="cover-source"
                inputMode="url"
                value={value.coverSource ?? ''}
                onChange={(event) =>
                  set('coverSource', event.target.value || null)
                }
                placeholder="Or paste an image URL"
                className="text-sm"
              />
            </Field>
          </div>
          <Checklist items={checklist} />
        </div>
      </aside>

      <div className="flex min-w-0 flex-col gap-6">
        <VndbBanner
          vndbId={value.vndbId}
          fetching={fetchingVndb}
          busy={busy}
          editMode={editMode}
          onFind={findOnVndb}
          onRefresh={onRefreshVndb}
        />

        <FormSection
          icon={ScrollText}
          title="Details"
          description="How the game appears in your library."
        >
          <FieldGroup className="grid md:grid-cols-2">
            <Field>
              <FieldLabel htmlFor="game-title">
                Title <RequiredMark />
              </FieldLabel>
              <VndbField loading={fetchingVndb}>
                <Input
                  id="game-title"
                  required
                  maxLength={300}
                  disabled={vndbLocked}
                  value={value.title}
                  onChange={(event) => set('title', event.target.value)}
                  placeholder="Visual novel title"
                />
              </VndbField>
            </Field>
            <Field>
              <FieldLabel htmlFor="game-alt-title">Japanese Title</FieldLabel>
              <VndbField loading={fetchingVndb}>
                <Input
                  id="game-alt-title"
                  lang="ja"
                  maxLength={300}
                  disabled={vndbLocked}
                  value={value.alternateTitle ?? ''}
                  onChange={(event) =>
                    set('alternateTitle', event.target.value || null)
                  }
                  placeholder="e.g. 日本語のタイトル"
                />
              </VndbField>
            </Field>
            <Field>
              <FieldLabel htmlFor="game-developer">
                Developer <RequiredMark />
              </FieldLabel>
              <VndbField loading={fetchingVndb}>
                <Input
                  id="game-developer"
                  required
                  maxLength={200}
                  disabled={vndbLocked}
                  value={value.developer}
                  onChange={(event) => set('developer', event.target.value)}
                  placeholder="Studio or developer name"
                />
              </VndbField>
            </Field>
            <Field>
              <FieldLabel>Release Date</FieldLabel>
              <VndbField loading={fetchingVndb}>
                <DatePicker
                  value={value.releaseDate}
                  onChange={(date) => set('releaseDate', date)}
                  disabled={vndbLocked}
                />
              </VndbField>
            </Field>
          </FieldGroup>
          <Field>
            <FieldLabel htmlFor="game-description">Description</FieldLabel>
            <VndbField loading={fetchingVndb}>
              <Textarea
                id="game-description"
                value={value.description}
                onChange={(event) => set('description', event.target.value)}
                placeholder="Synopsis or game description…"
                className="min-h-32 resize-y"
                disabled={vndbLocked}
              />
            </VndbField>
          </Field>
          <TokenInput
            label="Tags"
            values={value.customTags}
            placeholder="e.g. Romance, Drama"
            onChange={(items) => set('customTags', items)}
          />
        </FormSection>

        <div className="grid items-start gap-6 2xl:grid-cols-[minmax(0,1fr)_24rem]">
          <FormSection
            icon={Play}
            title="Launch"
            description="How VNexus starts the game and finds its walkthrough."
          >
            <Field>
              <FieldLabel htmlFor="game-executable">Executable</FieldLabel>
              <div className="flex gap-2">
                <Input
                  id="game-executable"
                  value={value.executablePath ?? ''}
                  onChange={(event) =>
                    set('executablePath', event.target.value || null)
                  }
                  placeholder="Path to the game's .exe"
                  className="flex-1 font-mono text-sm"
                />
                <Button
                  variant="outline"
                  type="button"
                  onClick={() => void chooseExecutable()}
                  className="shrink-0"
                >
                  <Folder />
                  Browse
                </Button>
              </div>
            </Field>
            <LaunchOptionFields value={value} set={set} />
          </FormSection>

          <FormSection
            icon={Radio}
            title="Discord"
            description="What Rich Presence shares while you play."
          >
            <DiscordFields value={value} set={set} />
          </FormSection>
        </div>

        <div className="sticky bottom-4 z-10 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-border/60 bg-background px-4 py-3 shadow-xl shadow-black/40">
          <p className="flex items-center gap-2 text-sm text-muted-foreground">
            {dirty && !missingRequired && (
              <span aria-hidden className="size-2 rounded-full bg-primary" />
            )}
            {missingRequired
              ? 'Title and developer are required'
              : dirty
                ? 'Unsaved changes'
                : 'No changes yet'}
          </p>
          <div className="flex items-center gap-2">
            <kbd className="mr-1 hidden rounded border border-border/60 bg-muted px-1.5 py-0.5 font-sans text-xs text-muted-foreground sm:inline">
              Ctrl S
            </kbd>
            <Button
              type="button"
              variant="ghost"
              onClick={onCancel}
              disabled={busy}
            >
              {editMode ? 'Cancel' : 'Reset'}
            </Button>
            <Button
              type="submit"
              className="min-w-32 font-semibold"
              disabled={!canSave}
            >
              <PendingLabel pending={saving}>
                {editMode ? 'Update Game' : 'Save Game'}
              </PendingLabel>
            </Button>
          </div>
        </div>
      </div>
    </form>
  );
}
