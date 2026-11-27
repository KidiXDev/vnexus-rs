import { format } from 'date-fns';
import {
  AppWindow,
  ArrowLeft,
  ArrowRight,
  Check,
  ExternalLink,
  FolderOpen,
  PencilLine,
  RotateCcw,
  X
} from 'lucide-react';
import { useState, type ReactNode } from 'react';

import { CoverImage } from '@/components/CoverImage';
import { PendingLabel } from '@/components/PendingLabel';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { plainVndbText } from '@/components/VndbText';
import { api, dialogs } from '@/lib/api';
import { cn } from '@/lib/utils';
import type { GameInput } from '@/types/models';

import {
  CoverPicker,
  DiscordFields,
  folderName,
  LaunchOptionFields,
  panel,
  pathParts,
  type SetField
} from './FormParts';
import { TokenInput } from './TokenInput';
import { VndbSearch } from './VndbSearch';

const steps = [
  { title: 'Find on VNDB', hint: 'Match the visual novel' },
  { title: 'Game Files', hint: 'Where it launches from' },
  { title: 'Review', hint: 'Check and save' }
] as const;

function Stepper({
  step,
  reachable,
  onStep
}: {
  step: number;
  reachable: number;
  onStep: (step: number) => void;
}) {
  return (
    <ol className={cn(panel, 'flex items-center gap-3 px-5 py-4')}>
      {steps.map((item, index) => {
        const done = index < step;
        const current = index === step;
        return (
          <li
            key={item.title}
            className={cn(
              'flex items-center gap-3',
              index < steps.length - 1 && 'flex-1'
            )}
          >
            <button
              type="button"
              disabled={index > reachable}
              onClick={() => onStep(index)}
              aria-current={current ? 'step' : undefined}
              className="flex items-center gap-3 rounded-lg p-1 pr-2 text-left transition-colors focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none enabled:hover:bg-muted/60 disabled:opacity-60"
            >
              <span
                className={cn(
                  'grid size-8 shrink-0 place-items-center rounded-full border text-sm font-semibold tabular-nums transition-colors',
                  done && 'border-primary bg-primary text-primary-foreground',
                  current && 'border-primary bg-primary/10 text-primary',
                  !done && !current && 'border-border text-muted-foreground'
                )}
              >
                {done ? (
                  <Check className="size-4" strokeWidth={3} />
                ) : (
                  index + 1
                )}
              </span>
              <span className="hidden min-w-0 md:block">
                <span
                  className={cn(
                    'block text-sm font-medium',
                    !current && !done && 'text-muted-foreground'
                  )}
                >
                  {item.title}
                </span>
                <span className="block text-xs text-muted-foreground">
                  {item.hint}
                </span>
              </span>
            </button>
            {index < steps.length - 1 && (
              <span
                aria-hidden
                className={cn(
                  'h-px flex-1 transition-colors',
                  done ? 'bg-primary' : 'bg-border'
                )}
              />
            )}
          </li>
        );
      })}
    </ol>
  );
}

function StepPanel({
  title,
  description,
  children
}: {
  title: string;
  description: string;
  children: ReactNode;
}) {
  return (
    <section className={cn(panel, 'flex flex-col gap-6 p-6')}>
      <header>
        <h2 className="text-lg font-semibold">{title}</h2>
        <p className="mt-1 text-sm text-muted-foreground">{description}</p>
      </header>
      {children}
    </section>
  );
}

function GameSummary({
  value,
  onChangeMatch
}: {
  value: GameInput;
  onChangeMatch: () => void;
}) {
  const year = value.releaseDate?.slice(0, 4);
  return (
    <aside className={cn(panel, 'flex flex-col gap-4 p-4')}>
      <div className="aspect-2/3 overflow-hidden rounded-lg bg-muted ring-1 ring-border/60">
        <CoverImage
          title={value.title || 'Game'}
          cover320={value.coverSource}
          cover640={value.coverSource}
          eager
          displayWidth={240}
          className="h-full w-full object-cover"
        />
      </div>
      <div className="min-w-0">
        <p className="line-clamp-2 font-semibold text-balance">{value.title}</p>
        <p className="mt-0.5 truncate text-sm text-muted-foreground">
          {[value.developer || 'Unknown developer', year]
            .filter(Boolean)
            .join(' · ')}
        </p>
      </div>
      <Button type="button" variant="outline" onClick={onChangeMatch}>
        Change Match
      </Button>
    </aside>
  );
}

function ExecutablePicker({
  path,
  onChoose,
  onClear
}: {
  path: string | null;
  onChoose: () => void;
  onClear: () => void;
}) {
  if (!path)
    return (
      <button
        type="button"
        onClick={onChoose}
        className="flex flex-col items-center justify-center gap-2 rounded-xl border-2 border-dashed border-border/70 bg-muted/20 px-6 py-9 text-center text-muted-foreground transition-colors hover:border-primary/60 hover:bg-primary/5 hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
      >
        <FolderOpen className="size-7 text-primary" />
        <strong className="text-sm font-medium text-foreground">
          Choose the game&apos;s executable
        </strong>
        <small className="text-xs">
          The .exe you would double-click to play, usually in the install
          folder.
        </small>
      </button>
    );

  return (
    <div className="flex items-center gap-4 rounded-xl border border-border/60 bg-muted/30 p-4">
      <span className="grid size-11 shrink-0 place-items-center rounded-lg bg-primary/10 text-primary">
        <AppWindow className="size-5" />
      </span>
      <div className="min-w-0 flex-1">
        <p className="truncate font-medium">{pathParts(path).at(-1)}</p>
        <p
          className="truncate font-mono text-xs text-muted-foreground"
          title={path}
        >
          {path}
        </p>
      </div>
      <Button type="button" variant="outline" onClick={onChoose}>
        Change
      </Button>
      <Button
        type="button"
        variant="ghost"
        size="icon"
        onClick={onClear}
        aria-label="Clear executable"
      >
        <X />
      </Button>
    </div>
  );
}

function MetaItem({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="min-w-0">
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className="truncate text-sm font-medium">{children}</dd>
    </div>
  );
}

function ReviewStep({
  value,
  set,
  onEditFiles
}: {
  value: GameInput;
  set: SetField;
  onEditFiles: () => void;
}) {
  const chooseCover = async () => {
    const path = await dialogs.image();
    if (typeof path === 'string') set('coverSource', path);
  };
  const released = value.releaseDate?.match(/^\d{4}-\d{2}-\d{2}$/u)
    ? format(new Date(`${value.releaseDate}T00:00:00`), 'PP')
    : value.releaseDate;
  const description = plainVndbText(value.description).trim();

  return (
    <section className={cn(panel, 'divide-y divide-border/60')}>
      <div className="grid gap-6 p-6 md:grid-cols-[11rem_minmax(0,1fr)] xl:grid-cols-[13rem_minmax(0,1fr)]">
        <CoverPicker
          title={value.title}
          cover320={value.coverSource}
          cover640={value.coverSource}
          disabled={false}
          onChoose={() => void chooseCover()}
          onRemove={() => set('coverSource', null)}
        />
        <div className="flex min-w-0 flex-col gap-5">
          <div>
            <h2 className="text-2xl font-bold text-balance">{value.title}</h2>
            {value.alternateTitle && (
              <p lang="ja" className="mt-1 text-muted-foreground">
                {value.alternateTitle}
              </p>
            )}
          </div>
          <dl className="grid grid-cols-2 gap-4 lg:grid-cols-3">
            <MetaItem label="Developer">
              {value.developer || 'Unknown'}
            </MetaItem>
            <MetaItem label="Released">{released || 'Unknown'}</MetaItem>
            {value.vndbId && (
              <MetaItem label="VNDB">
                <button
                  type="button"
                  onClick={() =>
                    void api.openExternalUrl(`https://vndb.org/${value.vndbId}`)
                  }
                  className="inline-flex items-center gap-1 text-primary hover:underline focus-visible:underline focus-visible:outline-none"
                >
                  {value.vndbId}
                  <ExternalLink className="size-3" />
                </button>
              </MetaItem>
            )}
          </dl>
          {description && (
            <p className="line-clamp-6 text-sm leading-relaxed whitespace-pre-line text-muted-foreground">
              {description}
            </p>
          )}
        </div>
      </div>

      <div className="grid gap-6 p-6 lg:grid-cols-2">
        <TokenInput
          label="Tags"
          values={value.customTags}
          placeholder="e.g. Romance, Drama"
          onChange={(items) => set('customTags', items)}
        />
        <div className="flex flex-col gap-3">
          <div className="flex items-center justify-between">
            <span className="text-sm font-medium">Launch</span>
            <Button
              type="button"
              variant="ghost"
              size="sm"
              onClick={onEditFiles}
            >
              <PencilLine />
              Edit
            </Button>
          </div>
          <dl className="grid gap-2 rounded-lg border border-border/60 bg-muted/20 p-3 text-sm">
            <div className="flex justify-between gap-4">
              <dt className="text-muted-foreground">Executable</dt>
              <dd
                className={cn(
                  'truncate font-mono text-xs leading-5',
                  !value.executablePath && 'font-sans text-amber-400'
                )}
                title={value.executablePath ?? undefined}
              >
                {pathParts(value.executablePath).at(-1) ?? 'Not set yet'}
              </dd>
            </div>
            <div className="flex justify-between gap-4">
              <dt className="text-muted-foreground">Arguments</dt>
              <dd className="truncate font-mono text-xs leading-5">
                {value.launchArguments.join(' ') || '—'}
              </dd>
            </div>
            <div className="flex justify-between gap-4">
              <dt className="text-muted-foreground">Japanese locale</dt>
              <dd>{value.launchInJapanese ? 'On' : 'Off'}</dd>
            </div>
          </dl>
        </div>
      </div>

      <FieldGroup className="grid gap-x-6 gap-y-4 p-6 lg:grid-cols-2">
        <span className="text-sm font-medium lg:col-span-2">Discord</span>
        <DiscordFields value={value} set={set} />
      </FieldGroup>
    </section>
  );
}

export function GameWizard({
  value,
  linkingId,
  saving,
  onChange,
  onLink,
  onSubmit,
  onReset,
  onManual
}: {
  value: GameInput;
  linkingId: string | null;
  saving: boolean;
  onChange: (value: GameInput) => void;
  onLink: (vndbId: string) => Promise<boolean>;
  onSubmit: () => void;
  onReset: () => Promise<boolean>;
  onManual: () => void;
}) {
  const [step, setStep] = useState(value.vndbId ? 2 : 0);
  const [query, setQuery] = useState(value.title);
  const set: SetField = (key, next) => onChange({ ...value, [key]: next });
  const linked = Boolean(value.vndbId);
  const reachable = linked ? steps.length - 1 : 0;
  const missingRequired = !value.title.trim() || !value.developer.trim();

  const chooseExecutable = async () => {
    const path = await dialogs.executable();
    if (typeof path !== 'string') return null;
    set('executablePath', path);
    return path;
  };
  const searchFromExecutable = async () => {
    const path = await chooseExecutable();
    const name = folderName(path);
    if (name.length >= 2) setQuery(name);
  };
  const link = async (vndbId: string) => {
    if (await onLink(vndbId)) setStep(1);
  };
  const reset = async () => {
    if (!(await onReset())) return;
    setQuery('');
    setStep(0);
  };

  const status = [
    linked ? `Matched ${value.title}` : 'Choose a result to continue',
    value.executablePath
      ? `Launches ${pathParts(value.executablePath).at(-1)}`
      : 'No executable yet. You can add it later.',
    missingRequired
      ? 'Title and developer are required'
      : 'Ready to add to your library'
  ][step];

  return (
    <div className="flex flex-col gap-6">
      <Stepper step={step} reachable={reachable} onStep={setStep} />

      {step === 0 && (
        <StepPanel
          title="Which visual novel are you adding?"
          description="Pick it from VNDB and the title, developer, release date, description and cover are filled in for you."
        >
          <VndbSearch
            key={query}
            query={query}
            selectedId={value.vndbId}
            pendingId={linkingId}
            onSearch={setQuery}
            onPickExecutable={() => void searchFromExecutable()}
            onSelect={(item) => void link(item.vndbId)}
            empty={
              <div className="flex flex-col items-center gap-2 rounded-xl border border-dashed border-border/70 px-6 py-14 text-center">
                <strong className="font-medium">Search VNDB to start</strong>
                <p className="max-w-md text-sm text-muted-foreground">
                  Type the title, or use{' '}
                  <span className="font-medium text-foreground">
                    Search from .exe
                  </span>{' '}
                  to pick the game and search by its folder name.
                </p>
              </div>
            }
          />
        </StepPanel>
      )}

      {step === 1 && (
        <div className="grid items-start gap-6 lg:grid-cols-[15rem_minmax(0,1fr)]">
          <GameSummary value={value} onChangeMatch={() => setStep(0)} />
          <StepPanel
            title="Where is the game installed?"
            description="Choose the executable VNexus should start. You can skip this and add it later."
          >
            <ExecutablePicker
              path={value.executablePath}
              onChoose={() => void chooseExecutable()}
              onClear={() => set('executablePath', null)}
            />
            <FieldGroup>
              <LaunchOptionFields value={value} set={set} />
            </FieldGroup>
          </StepPanel>
        </div>
      )}

      {step === 2 && (
        <ReviewStep value={value} set={set} onEditFiles={() => setStep(1)} />
      )}

      <div className="sticky bottom-4 z-10 flex flex-wrap items-center gap-3 rounded-xl border border-border/60 bg-background px-4 py-3 shadow-xl shadow-black/40">
        {step === 0 ? (
          <Button type="button" variant="ghost" onClick={onManual}>
            <PencilLine />
            Enter Manually
          </Button>
        ) : (
          <Button
            type="button"
            variant="ghost"
            onClick={() => setStep(step - 1)}
          >
            <ArrowLeft />
            Back
          </Button>
        )}
        <p className="min-w-0 flex-1 truncate text-sm text-muted-foreground">
          {status}
        </p>
        {linked && (
          <Button type="button" variant="ghost" onClick={() => void reset()}>
            <RotateCcw />
            Start Over
          </Button>
        )}
        {step < 2 ? (
          <Button
            type="button"
            className="min-w-32 font-semibold"
            disabled={!linked || linkingId !== null}
            onClick={() => setStep(step + 1)}
          >
            {step === 1 && !value.executablePath ? 'Skip' : 'Next'}
            <ArrowRight />
          </Button>
        ) : (
          <Button
            type="button"
            className="min-w-32 font-semibold"
            disabled={saving || missingRequired}
            onClick={onSubmit}
          >
            <PendingLabel pending={saving}>Add to Library</PendingLabel>
          </Button>
        )}
      </div>
    </div>
  );
}
