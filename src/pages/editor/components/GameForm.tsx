import { PendingLabel } from '@/components/PendingLabel';
import {
  Folder,
  LockIcon,
  LockOpenIcon,
  RefreshCcw,
  SearchIcon,
  Upload
} from 'lucide-react';
import type { ReactNode } from 'react';
import { CoverImage } from '@/components/CoverImage';
import { Button } from '@/components/ui/button';
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle
} from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { Switch } from '@/components/ui/switch';
import { Textarea } from '@/components/ui/textarea';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger
} from '@/components/ui/tooltip';
import { dialogs } from '@/lib/api';
import { cn } from '@/lib/utils';
import type { GameInput } from '@/types/models';
import { DatePicker } from './DatePicker';
import { TokenInput } from './TokenInput';

function VndbField({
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
            'animate-in fade-in absolute inset-0 duration-200',
            className
          )}
        />
      )}
    </div>
  );
}

export function GameForm({
  value,
  preview320,
  preview640,
  linked,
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
  preview320: string | null;
  preview640: string | null;
  linked: boolean;
  saving: boolean;
  fetchingVndb: boolean;
  editMode: boolean;
  onChange: (value: GameInput) => void;
  onVndb: () => void;
  onRefreshVndb: () => void;
  onSubmit: () => void;
  onCancel: () => void;
}) {
  const busy = saving || fetchingVndb;
  const vndbLocked = linked || fetchingVndb;
  const set = <K extends keyof GameInput>(key: K, next: GameInput[K]) =>
    onChange({ ...value, [key]: next });
  const chooseExecutable = async () => {
    const path = await dialogs.executable();
    if (typeof path === 'string') set('executablePath', path);
  };
  const chooseCover = async () => {
    const path = await dialogs.image();
    if (typeof path === 'string') set('coverSource', path);
  };
  const selectedCover =
    value.coverSource && value.coverSource !== preview320
      ? value.coverSource
      : preview320;
  const selectedCover640 =
    value.coverSource && value.coverSource !== preview640
      ? value.coverSource
      : preview640;

  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        onSubmit();
      }}
      className="flex flex-col-reverse items-start gap-6 pb-8 lg:flex-row lg:gap-8"
    >
      <div className="w-full min-w-0 flex-1 space-y-6">
        <Card className="glassmorphism gap-0 border-border/30 shadow-sm">
          <CardHeader className="border-b border-border/10 pb-4">
            <div className="flex items-center justify-between">
              <div>
                <CardTitle className="text-2xl font-semibold">
                  Game Information
                </CardTitle>
                <CardDescription className="mt-1 flex items-center gap-2 text-sm">
                  {fetchingVndb ? (
                    <>
                      <Spinner className="size-3.5 text-primary" />
                      Fetching metadata from VNDB…
                    </>
                  ) : (
                    'Enter the details of your visual novel'
                  )}
                </CardDescription>
              </div>
              <Tooltip>
                <TooltipTrigger
                  render={
                    <Button
                      type="button"
                      variant="secondary"
                      size="icon"
                      className="transition-colors hover:bg-primary hover:text-primary-foreground"
                      onClick={linked ? onRefreshVndb : onVndb}
                      disabled={busy}
                      aria-label={
                        editMode && linked
                          ? 'Refresh from VNDB'
                          : 'Find on VNDB'
                      }
                    />
                  }
                >
                  {fetchingVndb ? (
                    <Spinner />
                  ) : editMode && linked ? (
                    <RefreshCcw />
                  ) : (
                    <SearchIcon />
                  )}
                </TooltipTrigger>
                <TooltipContent>
                  {editMode && linked
                    ? 'Update game information from VNDB'
                    : 'Search visual novel from VNDB'}
                </TooltipContent>
              </Tooltip>
            </div>
          </CardHeader>
          <CardContent className="space-y-6">
            <div className="grid grid-cols-1 gap-6 md:grid-cols-2">
              <div className="space-y-2">
                <Label htmlFor="game-title">
                  Title <span className="text-destructive">*</span>
                </Label>
                <VndbField loading={fetchingVndb}>
                  <Input
                    id="game-title"
                    required
                    maxLength={300}
                    disabled={vndbLocked}
                    value={value.title}
                    onChange={(event) => set('title', event.target.value)}
                    placeholder="Visual Novel Title"
                    className="bg-background/50 focus-visible:ring-primary/50"
                  />
                </VndbField>
              </div>
              <div className="space-y-2">
                <Label htmlFor="game-alt-title">Japanese Title</Label>
                <VndbField loading={fetchingVndb}>
                  <Input
                    id="game-alt-title"
                    maxLength={300}
                    disabled={vndbLocked}
                    value={value.alternateTitle ?? ''}
                    onChange={(event) =>
                      set('alternateTitle', event.target.value || null)
                    }
                    placeholder="e.g. 日本語のタイトル"
                    className="bg-background/50 focus-visible:ring-primary/50"
                  />
                </VndbField>
              </div>
            </div>
            <div className="grid grid-cols-1 gap-6 md:grid-cols-2">
              <div className="space-y-2">
                <Label htmlFor="game-developer">
                  Developer <span className="text-destructive">*</span>
                </Label>
                <VndbField loading={fetchingVndb}>
                  <Input
                    id="game-developer"
                    required
                    maxLength={200}
                    disabled={vndbLocked}
                    value={value.developer}
                    onChange={(event) => set('developer', event.target.value)}
                    placeholder="Studio or Developer name"
                    className="bg-background/50 focus-visible:ring-primary/50"
                  />
                </VndbField>
              </div>
              <div className="space-y-2">
                <Label>Release Date</Label>
                <VndbField loading={fetchingVndb}>
                  <DatePicker
                    value={value.releaseDate}
                    onChange={(date) => set('releaseDate', date)}
                    disabled={vndbLocked}
                  />
                </VndbField>
              </div>
            </div>
            <div className="space-y-2">
              <Label htmlFor="game-description">Description</Label>
              <VndbField loading={fetchingVndb}>
                <Textarea
                  id="game-description"
                  value={value.description}
                  onChange={(event) => set('description', event.target.value)}
                  placeholder="Synopsis or game description..."
                  className="min-h-30 resize-y bg-background/50 focus-visible:ring-primary/50"
                  disabled={vndbLocked}
                />
              </VndbField>
            </div>
            <div className="space-y-2">
              <Label htmlFor="game-executable">Executable Path</Label>
              <div className="flex gap-2">
                <Input
                  id="game-executable"
                  value={value.executablePath ?? ''}
                  onChange={(event) =>
                    set('executablePath', event.target.value || null)
                  }
                  placeholder="Browse for .exe file"
                  className="flex-1 bg-background/50 font-mono text-sm focus-visible:ring-primary/50"
                />
                <Button
                  variant="secondary"
                  type="button"
                  onClick={() => void chooseExecutable()}
                  className="shrink-0 transition-colors hover:bg-primary hover:text-primary-foreground"
                >
                  <Folder />
                  Browse
                </Button>
              </div>
            </div>
            <div className="space-y-2">
              <Label htmlFor="game-walkthrough">Walkthrough Link</Label>
              <Input
                id="game-walkthrough"
                inputMode="url"
                value={value.walkthroughUrl ?? ''}
                onChange={(event) =>
                  set('walkthroughUrl', event.target.value || null)
                }
                placeholder="Automatic (Seiya Saiga)"
                className="bg-background/50 text-sm focus-visible:ring-primary/50"
              />
              <p className="text-xs text-muted-foreground">
                Paste an HTTPS link to use your own walkthrough, or leave empty
                to find one on Seiya Saiga automatically.
              </p>
            </div>
            <div className="space-y-6 pt-2">
              <TokenInput
                label="Launch Arguments"
                values={value.launchArguments}
                placeholder="e.g. -fullscreen"
                onChange={(items) => set('launchArguments', items)}
              />
              <TokenInput
                label="Tags"
                hint="Local tags stay unchanged when VNDB metadata refreshes."
                values={value.customTags}
                placeholder="e.g. Romance, Drama"
                onChange={(items) => set('customTags', items)}
              />
            </div>
            <div className="mt-6 flex flex-col gap-4 border-t border-border/10 pt-6 sm:flex-row">
              <Button
                type="submit"
                size="lg"
                className="flex-1 text-base font-semibold shadow-md active:scale-[0.99]"
                disabled={
                  busy || !value.title.trim() || !value.developer.trim()
                }
              >
                <PendingLabel pending={saving}>
                  {editMode ? 'Update Game' : 'Save Game'}
                </PendingLabel>
              </Button>
              <Button
                type="button"
                variant="outline"
                size="lg"
                className="flex-1 text-base font-semibold active:scale-[0.99]"
                onClick={onCancel}
                disabled={busy}
              >
                {editMode ? 'Cancel' : 'Reset'}
              </Button>
            </div>
          </CardContent>
        </Card>
      </div>

      <div className="flex w-full shrink-0 flex-col gap-6 lg:w-[320px] xl:w-95">
        <Card className="glassmorphism gap-0 border-border/30 shadow-sm">
          <CardHeader className="border-b border-border/10 bg-muted/10 pb-4">
            <CardTitle className="text-lg">Cover Image</CardTitle>
            <CardDescription>Main artwork for the game</CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <VndbField loading={fetchingVndb} className="rounded-xl">
              <button
                type="button"
                disabled={fetchingVndb}
                onClick={() => void chooseCover()}
                className="group relative flex aspect-2/3 w-full items-center justify-center overflow-hidden rounded-xl border-2 border-dashed border-border/50 bg-muted/30 shadow-inner transition-all hover:border-primary/50 hover:bg-muted/50"
              >
                {selectedCover ? (
                  <>
                    <CoverImage
                      title={value.title || 'Game'}
                      cover320={selectedCover}
                      cover640={selectedCover640}
                      eager
                      displayWidth={380}
                      className="h-full w-full object-cover transition-transform duration-700"
                    />
                    <span className="absolute inset-0 flex items-center justify-center bg-black/50 opacity-0 backdrop-blur-sm transition-opacity duration-300 group-hover:opacity-100">
                      <span className="flex flex-col items-center text-sm font-medium text-white">
                        <Upload className="mb-2 size-8" />
                        Change Cover
                      </span>
                    </span>
                  </>
                ) : (
                  <span className="p-6 text-center text-muted-foreground transition-colors group-hover:text-foreground">
                    <span className="mb-4 inline-flex rounded-full border border-border/20 bg-background/80 p-4 shadow-sm">
                      <Upload className="size-6 text-primary" />
                    </span>
                    <strong className="block text-sm font-medium">
                      Upload Cover Art
                    </strong>
                    <small className="mt-1 block opacity-70">
                      Recommended: 2:3 ratio
                    </small>
                  </span>
                )}
              </button>
            </VndbField>
            <div className="space-y-2">
              <Label
                htmlFor="cover-source"
                className="text-xs font-semibold tracking-wider text-muted-foreground uppercase"
              >
                Or provide an Image URL
              </Label>
              <Input
                id="cover-source"
                value={value.coverSource ?? ''}
                onChange={(event) =>
                  set('coverSource', event.target.value || null)
                }
                placeholder="https://..."
                className="bg-background/50 text-sm focus-visible:ring-primary/50"
              />
            </div>
          </CardContent>
        </Card>

        <Card className="glassmorphism gap-0 border-border/30 shadow-sm">
          <CardHeader className="border-b border-border/10 bg-muted/10 pb-4">
            <CardTitle className="text-lg">Integrations</CardTitle>
          </CardHeader>
          <CardContent className="space-y-4 px-2">
            <div className="flex items-center justify-between rounded-xl border border-border/40 bg-background/30 p-4 shadow-sm transition-colors hover:bg-background/50">
              <span className="space-y-1">
                <Label
                  htmlFor="discord-disabled"
                  className="block text-sm font-medium"
                >
                  Disable Discord RPC
                </Label>
                <small className="text-xs text-muted-foreground">
                  Hide playing status on Discord.
                </small>
              </span>
              <Switch
                id="discord-disabled"
                checked={value.discordDisabled}
                onCheckedChange={(checked) => set('discordDisabled', checked)}
              />
            </div>
            <div className="flex items-center justify-between rounded-xl border border-border/40 bg-background/30 p-4 shadow-sm transition-colors hover:bg-background/50">
              <span className="space-y-1">
                <Label
                  htmlFor="discord-hide-cover"
                  className="block text-sm font-medium"
                >
                  Hide Cover Art
                </Label>
                <small className="text-xs text-muted-foreground">
                  Don&apos;t show art in Discord RPC.
                </small>
              </span>
              <Switch
                id="discord-hide-cover"
                checked={value.discordHideCover}
                onCheckedChange={(checked) => set('discordHideCover', checked)}
              />
            </div>
          </CardContent>
        </Card>

        <Card className="glassmorphism gap-0 border-border/30 shadow-sm">
          <CardHeader className="border-b border-border/10 bg-muted/10 pb-4">
            <CardTitle className="flex items-center text-lg">
              VNDB Linkage{' '}
              {linked ? (
                <LockIcon className="ml-2 size-4" />
              ) : (
                <LockOpenIcon className="ml-2 size-4" />
              )}
            </CardTitle>
          </CardHeader>
          <CardContent>
            <Input
              value={value.vndbId ?? ''}
              readOnly
              placeholder="Unlinked"
              className="border-dashed bg-muted/30 text-center font-mono text-sm"
            />
          </CardContent>
        </Card>
      </div>
    </form>
  );
}
