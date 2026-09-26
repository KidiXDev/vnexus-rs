import { useQuery } from '@tanstack/react-query';
import {
  Eye,
  EyeOff,
  Heart,
  Image as ImageIcon,
  Mars,
  RefreshCw,
  Star,
  UserRound,
  Users,
  Venus
} from 'lucide-react';
import { useEffect, useMemo, useState, type ReactNode } from 'react';
import { ErrorState } from '@/components/Page';
import { RemoteImage } from '@/components/RemoteImage';
import { preloadImage } from '@/lib/image-cache';
import { plainVndbText, VndbText } from '@/components/VndbText';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle
} from '@/components/ui/dialog';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger
} from '@/components/ui/dropdown-menu';
import { Separator } from '@/components/ui/separator';
import { Skeleton } from '@/components/ui/skeleton';
import { api, errorMessage } from '@/lib/api';
import { imageAllowed, remoteImage } from '@/lib/covers';
import { queryKeys } from '@/lib/query';
import { staggerStyle } from '@/lib/utils';
import { useModal } from '@/hooks/use-modal';
import type {
  SpoilerLevel,
  VndbCharacter,
  VndbContentConfig,
  VndbTrait
} from '@/types/models';

const TRAIT_LIMIT = 5;
const spoilerLimit: Record<SpoilerLevel, number> = {
  none: 0,
  minor: 1,
  major: 2
};
const roleOrder = ['main', 'primary', 'side', 'appears'] as const;
const roleLabels: Record<
  string,
  { label: string; icon: ReactNode; color: string }
> = {
  main: {
    label: 'Protagonist',
    icon: <UserRound />,
    color: 'border-blue-500/30 bg-blue-500/20 text-blue-300'
  },
  primary: {
    label: 'Main Character',
    icon: <Heart />,
    color: 'border-red-500/30 bg-red-500/20 text-red-300'
  },
  side: {
    label: 'Side Character',
    icon: <Users />,
    color: 'border-green-500/30 bg-green-500/20 text-green-300'
  },
  appears: {
    label: 'Makes an Appearance',
    icon: <Star />,
    color: 'border-purple-500/30 bg-purple-500/20 text-purple-300'
  }
};

function roleFor(character: VndbCharacter): string {
  return roleOrder.includes(character.role as (typeof roleOrder)[number])
    ? character.role
    : 'appears';
}

function CharacterSkeleton() {
  return (
    <div className="space-y-8" aria-label="Loading VNDB characters">
      <div className="flex items-center gap-3">
        <Skeleton className="h-6 w-32" />
        <Skeleton className="h-4 w-24" />
      </div>
      <div className="grid grid-cols-3 gap-4 sm:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 2xl:grid-cols-7">
        {Array.from({ length: 14 }, (_, index) => (
          <div key={index} className="space-y-3">
            <Skeleton className="aspect-4/5 w-full rounded-xl" />
            <div className="space-y-2 px-2">
              <Skeleton className="h-5 w-3/4" />
              <Skeleton className="h-3 w-full" />
              <Skeleton className="h-3 w-5/6" />
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

function CharacterCard({
  character,
  index,
  config,
  onSelect
}: {
  character: VndbCharacter;
  index: number;
  config: VndbContentConfig;
  onSelect: () => void;
}) {
  const image =
    character.image && imageAllowed(character.image, config)
      ? character.image
      : null;
  return (
    <button
      type="button"
      className="stagger-in group w-full text-left [content-visibility:auto] [contain-intrinsic-size:220px_400px]"
      style={staggerStyle(index)}
      aria-label={`View ${character.name}`}
      onClick={onSelect}
      onPointerEnter={() =>
        image && void preloadImage(remoteImage(image, true))
      }
      onFocus={() => image && void preloadImage(remoteImage(image, true))}
    >
      <Card className="h-100 cursor-pointer gap-0 overflow-hidden border-border/30 bg-card p-0 transition-colors duration-150 group-hover:border-primary/40">
        <CardContent className="h-full p-0">
          <div className="relative aspect-4/5 overflow-hidden">
            {image ? (
              <RemoteImage
                src={remoteImage(image)}
                alt={character.name}
                loading="lazy"
                decoding="async"
                className="h-full w-full"
                imageClassName="h-full w-full object-cover transition-transform duration-300 group-hover:scale-105"
              />
            ) : (
              <span className="flex h-full w-full items-center justify-center bg-muted/20 text-muted-foreground">
                <ImageIcon className="size-16" />
              </span>
            )}
          </div>
          <div className="space-y-2 p-4">
            <h3 className="line-clamp-1 font-semibold text-foreground">
              {character.name}
            </h3>
            <div className="line-clamp-3 text-sm leading-relaxed text-muted-foreground">
              {plainVndbText(character.description || 'No description')}
            </div>
          </div>
        </CardContent>
      </Card>
    </button>
  );
}

function SpoilerSelect({
  value,
  onChange
}: {
  value: SpoilerLevel;
  onChange: (level: SpoilerLevel) => void;
}) {
  const options: {
    value: SpoilerLevel;
    label: string;
    description: string;
    icon: typeof Eye;
  }[] = [
    {
      value: 'none',
      label: 'No Spoilers',
      description: 'Hide all spoiler content',
      icon: EyeOff
    },
    {
      value: 'minor',
      label: 'Minor Spoilers',
      description: 'Show minor plot details',
      icon: Eye
    },
    {
      value: 'major',
      label: 'Major Spoilers',
      description: 'Show major plot details',
      icon: Eye
    }
  ];
  const current =
    options.find((option) => option.value === value) ?? options[0];
  const CurrentIcon = current.icon;
  const major = value === 'major';
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button
            variant="outline"
            size="sm"
            className={`glassmorphism h-8 border-border/30 px-3 hover:border-primary/40 ${major ? 'border-red-500/30 text-red-400 hover:border-red-400' : ''}`}
          />
        }
      >
        <CurrentIcon /> <span className="text-xs">{current.label}</span>
      </DropdownMenuTrigger>
      <DropdownMenuContent
        align="end"
        className="glassmorphism w-64 border-border/30"
      >
        {options.map((option) => {
          const Icon = option.icon;
          const optionMajor = option.value === 'major';
          return (
            <DropdownMenuItem
              key={option.value}
              className={`flex cursor-pointer items-center gap-3 p-3 ${optionMajor ? 'text-red-400 focus:bg-red-500/10 focus:text-red-300' : ''}`}
              onClick={() => onChange(option.value)}
            >
              <Icon className="shrink-0" />
              <span className="flex flex-col">
                <strong className="text-sm font-medium">{option.label}</strong>
                <small className="text-xs text-muted-foreground">
                  {option.description}
                </small>
              </span>
              {value === option.value && (
                <Badge
                  variant="secondary"
                  className={`ml-auto text-xs ${optionMajor ? 'border-red-500/30 bg-red-500/20 text-red-300' : ''}`}
                >
                  Active
                </Badge>
              )}
            </DropdownMenuItem>
          );
        })}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function CharacterTraits({
  character,
  spoiler,
  config
}: {
  character: VndbCharacter;
  spoiler: SpoilerLevel;
  config: VndbContentConfig;
}) {
  const [expanded, setExpanded] = useState<Record<string, boolean>>({});
  const preferred = [
    'Hair',
    'Eyes',
    'Body',
    'Clothes',
    'Items',
    'Personality',
    'Role'
  ];
  const last = [
    'Engages in',
    'Subject of',
    'Engages in (Sexual)',
    'Subject of (Sexual)'
  ];
  const groups = character.traits.reduce<Record<string, VndbTrait[]>>(
    (all, trait) => {
      if (trait.spoiler <= spoilerLimit[spoiler])
        (all[trait.groupName ?? 'Other'] ??= []).push(trait);
      return all;
    },
    {}
  );
  const middle = Object.keys(groups)
    .filter((group) => !preferred.includes(group) && !last.includes(group))
    .toSorted();
  const order = [
    ...preferred.filter((group) => groups[group]),
    ...middle,
    ...last.filter((group) => groups[group])
  ];
  if (order.length === 0) return null;
  return (
    <div className="space-y-4">
      {order.map((group) => {
        if (group.includes('(Sexual)') && config.explicit !== 'explicit')
          return null;
        const traits = groups[group].toSorted((left, right) =>
          left.name.localeCompare(right.name)
        );
        const shown = expanded[group] ? traits : traits.slice(0, TRAIT_LIMIT);
        return (
          <section key={group} className="space-y-2">
            <h4 className="text-sm font-semibold">{group}</h4>
            <div className="flex flex-wrap gap-1.5">
              {shown.map((trait) => (
                <Badge
                  key={trait.id}
                  variant="secondary"
                  className={`text-xs ${trait.spoiler === 1 ? 'border-yellow-500/30 bg-yellow-500/20 text-yellow-500' : trait.spoiler === 2 ? 'border-red-500/30 bg-red-500/20 text-red-500' : group.includes('(Sexual)') ? 'border-pink-500/30 bg-pink-500/20 text-pink-500' : ''}`}
                >
                  {trait.name}
                </Badge>
              ))}
              {!expanded[group] && traits.length > TRAIT_LIMIT && (
                <button
                  type="button"
                  className="ml-2 rounded-md border border-border bg-muted px-2 py-0.5 text-xs font-medium text-primary hover:bg-muted/80 focus-visible:ring-2 focus-visible:ring-primary/50"
                  onClick={() =>
                    setExpanded((current) => ({ ...current, [group]: true }))
                  }
                >
                  +{traits.length - TRAIT_LIMIT} more
                </button>
              )}
            </div>
          </section>
        );
      })}
    </div>
  );
}

function CharacterDialog({
  open,
  character,
  characters,
  spoiler,
  config,
  onClose,
  onOpenChangeComplete,
  onSelect
}: {
  open: boolean;
  character: VndbCharacter | null;
  characters: VndbCharacter[];
  spoiler: SpoilerLevel;
  config: VndbContentConfig;
  onClose: () => void;
  onOpenChangeComplete: (open: boolean) => void;
  onSelect: (character: VndbCharacter) => void;
}) {
  if (!character) return null;
  const image =
    character.image && imageAllowed(character.image, config)
      ? character.image
      : null;
  const gender = (character.gender ?? character.sex ?? '').toLowerCase();
  const measurements =
    character.measurements?.length === 3 ? character.measurements : null;
  const birthday =
    character.birthday?.length === 2
      ? `${character.birthday[0]}/${character.birthday[1]}`
      : 'Unknown';
  const openLinked = (id: string) => {
    const linked = characters.find((candidate) => candidate.vndbId === id);
    if (linked) onSelect(linked);
  };
  return (
    <Dialog
      open={open}
      onOpenChange={(nextOpen) => {
        if (!nextOpen) onClose();
      }}
      onOpenChangeComplete={onOpenChangeComplete}
    >
      <DialogContent className="flex h-[80vh] min-w-[80vw] flex-col gap-0 overflow-hidden bg-background/95 p-0 backdrop-blur-xl sm:max-w-[80vw]">
        <DialogHeader className="shrink-0 border-b border-border/50 p-6 pb-4">
          <DialogTitle className="flex items-center gap-3 text-2xl font-bold">
            <UserRound className="text-primary" /> {character.name}
            {gender.startsWith('m') && (
              <Mars className="size-6 text-blue-500" />
            )}
            {gender.startsWith('f') && (
              <Venus className="size-6 text-pink-500" />
            )}
          </DialogTitle>
          {character.originalName && (
            <p className="text-sm font-medium text-muted-foreground">
              {character.originalName}
            </p>
          )}
        </DialogHeader>
        <div className="min-h-0 flex-1 overflow-y-auto">
          <div
            key={character.vndbId}
            className="animate-in fade-in slide-in-from-bottom-2 flex flex-col gap-8 p-6 duration-300 md:flex-row"
          >
            <aside className="mx-auto w-64 shrink-0 md:mx-0 md:w-72 lg:w-80">
              <div className="relative aspect-4/5 overflow-hidden rounded-xl border border-border/50 bg-muted/20 shadow-xl">
                {image ? (
                  <RemoteImage
                    src={remoteImage(image, true)}
                    alt={character.name}
                    className="h-full w-full"
                    imageClassName="h-full w-full object-cover"
                  />
                ) : (
                  <span className="flex h-full items-center justify-center text-muted-foreground">
                    <ImageIcon className="size-16 opacity-50" />
                  </span>
                )}
              </div>
              <div className="mt-4 rounded-lg border border-border/50 bg-muted/30 p-4 text-center">
                <span className="mb-2 block text-sm font-medium uppercase tracking-wider text-muted-foreground">
                  Voiced By
                </span>
                {character.voiceActors.length > 0 ? (
                  <div className="space-y-1.5">
                    {character.voiceActors.map((actor) => (
                      <div key={actor.staffId} className="text-sm font-medium">
                        {actor.name}
                        {actor.note && (
                          <small className="ml-1 text-muted-foreground">
                            ({actor.note})
                          </small>
                        )}
                      </div>
                    ))}
                  </div>
                ) : (
                  <p className="text-sm italic text-muted-foreground">
                    Not Voiced
                  </p>
                )}
              </div>
            </aside>
            <div className="min-w-0 flex-1 space-y-8">
              <div className="grid grid-cols-2 gap-3 text-sm sm:grid-cols-3">
                <Fact
                  label="Age"
                  value={character.age?.toString() ?? 'Unknown'}
                />
                <Fact
                  label="Height"
                  value={
                    character.height === null ? '-' : `${character.height}cm`
                  }
                />
                <Fact
                  label="Weight"
                  value={
                    character.weight === null ? '-' : `${character.weight}kg`
                  }
                />
                <Fact label="Birthday" value={birthday} />
                <Fact
                  label="Blood Type"
                  value={character.bloodType?.toUpperCase() ?? '-'}
                />
                <Fact
                  label="Gender"
                  value={character.gender ?? character.sex ?? '-'}
                />
              </div>
              {measurements && (
                <section className="rounded-lg border border-border/50 bg-muted/30 p-4">
                  <h3 className="mb-2 text-sm font-medium">Measurements</h3>
                  <div className="flex flex-wrap gap-3 text-sm">
                    <Measurement label="Bust" value={measurements[0]} />
                    <Measurement label="Waist" value={measurements[1]} />
                    <Measurement label="Hips" value={measurements[2]} />
                  </div>
                </section>
              )}
              <section className="space-y-3">
                <h3 className="border-b border-border/50 pb-2 text-lg font-semibold">
                  About
                </h3>
                <div className="rounded-xl border border-border/50 bg-muted/30 p-4 text-sm leading-relaxed text-foreground/80">
                  {character.description ? (
                    <VndbText onCharacter={openLinked}>
                      {character.description}
                    </VndbText>
                  ) : (
                    <span className="italic text-muted-foreground">
                      No Description
                    </span>
                  )}
                </div>
              </section>
              {character.traits.length > 0 && (
                <section className="space-y-4">
                  <h3 className="flex items-center gap-2 border-b border-border/50 pb-2 text-lg font-semibold">
                    <Star className="text-primary" /> Traits
                  </h3>
                  <CharacterTraits
                    character={character}
                    spoiler={spoiler}
                    config={config}
                  />
                </section>
              )}
            </div>
          </div>
        </div>
      </DialogContent>
    </Dialog>
  );
}

function Fact({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-lg border border-border/50 bg-muted/30 p-3">
      <span className="font-medium text-muted-foreground">{label}:</span>{' '}
      {value}
    </div>
  );
}

function Measurement({ label, value }: { label: string; value: number }) {
  return (
    <span className="rounded-md border border-border/50 bg-background px-3 py-1.5 shadow-xs">
      {label}: {value}cm
    </span>
  );
}

export function CharactersTab({
  vndbId,
  config
}: {
  vndbId: string | null;
  config: VndbContentConfig;
}) {
  const [spoiler, setSpoiler] = useState<SpoilerLevel>(config.spoiler);
  const characterModal = useModal<VndbCharacter>();
  const [refreshing, setRefreshing] = useState(false);
  const [refreshError, setRefreshError] = useState<string | null>(null);
  const characters = useQuery({
    queryKey: queryKeys.vndbCharacters(vndbId ?? 'unlinked'),
    queryFn: () => api.getVndbCharacters(vndbId as string),
    enabled: Boolean(vndbId),
    staleTime: 24 * 60 * 60_000
  });
  const visible = useMemo(
    () =>
      characters.data?.filter(
        (character) => character.spoiler <= spoilerLimit[spoiler]
      ) ?? [],
    [characters.data, spoiler]
  );
  const groups = useMemo(
    () =>
      roleOrder
        .map(
          (role) =>
            [
              role,
              visible
                .filter((character) => roleFor(character) === role)
                .toSorted((left, right) => left.name.localeCompare(right.name))
            ] as const
        )
        .filter(([, items]) => items.length > 0),
    [visible]
  );

  useEffect(() => setSpoiler(config.spoiler), [config.spoiler, vndbId]);

  async function refresh() {
    if (!vndbId) return;
    setRefreshing(true);
    setRefreshError(null);
    try {
      await api.getVndbCharacters(vndbId, true);
      await characters.refetch();
    } catch (error) {
      setRefreshError(errorMessage(error));
    } finally {
      setRefreshing(false);
    }
  }

  if (!vndbId)
    return (
      <EmptyCharacters label="Link this game to VNDB to view characters." />
    );
  if (characters.isPending) return <CharacterSkeleton />;
  if (characters.isError)
    return (
      <ErrorState
        message={errorMessage(characters.error)}
        retry={() => void characters.refetch()}
      />
    );
  if (groups.length === 0)
    return (
      <EmptyCharacters label="No characters match your spoiler settings." />
    );

  return (
    <div className="space-y-8 select-none">
      {groups.map(([role, items], groupIndex) => (
        <section key={role}>
          <header className="mb-6 flex items-center justify-between">
            <div className="flex items-center gap-3">
              <Badge
                variant="outline"
                className={`flex items-center gap-2 ${roleLabels[role].color}`}
              >
                {roleLabels[role].icon}
                {roleLabels[role].label}
              </Badge>
              <span className="text-sm text-muted-foreground">
                {items.length} character{items.length === 1 ? '' : 's'}
              </span>
            </div>
            {groupIndex === 0 && (
              <div className="flex items-center gap-2">
                <Button
                  variant="outline"
                  size="icon-sm"
                  aria-label="Refresh characters"
                  disabled={refreshing}
                  onClick={() => void refresh()}
                >
                  <RefreshCw
                    className={
                      refreshing
                        ? 'animate-spin text-primary'
                        : 'text-muted-foreground'
                    }
                  />
                </Button>
                <SpoilerSelect value={spoiler} onChange={setSpoiler} />
              </div>
            )}
          </header>
          {groupIndex === 0 && refreshError && (
            <p className="mb-4 text-sm text-destructive">{refreshError}</p>
          )}
          <div className="grid grid-cols-3 gap-4 sm:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 2xl:grid-cols-7">
            {items.map((character, index) => (
              <CharacterCard
                key={character.vndbId}
                character={character}
                index={index}
                config={config}
                onSelect={() => characterModal.show(character)}
              />
            ))}
          </div>
          {groupIndex < groups.length - 1 && <Separator className="mt-8" />}
        </section>
      ))}
      <CharacterDialog
        open={characterModal.open}
        character={characterModal.data}
        characters={characters.data ?? []}
        spoiler={spoiler}
        config={config}
        onClose={characterModal.close}
        onOpenChangeComplete={characterModal.dialogProps.onOpenChangeComplete}
        onSelect={characterModal.show}
      />
    </div>
  );
}

function EmptyCharacters({ label }: { label: string }) {
  return (
    <div className="flex h-100 flex-col items-center justify-center py-12 text-muted-foreground">
      <UserRound className="mb-4 size-12" />
      <span className="text-lg">{label}</span>
    </div>
  );
}
