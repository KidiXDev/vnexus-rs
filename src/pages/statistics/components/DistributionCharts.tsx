import { useNavigate } from 'react-router';
import {
  Bar,
  BarChart,
  CartesianGrid,
  Pie,
  PieChart,
  Rectangle,
  XAxis,
  YAxis,
  type BarShapeProps
} from 'recharts';

import {
  ChartContainer,
  ChartTooltip,
  ChartTooltipContent,
  type ChartConfig
} from '@/components/ui/chart';
import {
  formatDuration,
  formatPercent,
  playtimeShareSlices,
  tagChartItems,
  type PlaytimeShareSlice
} from '@/lib/statistics';
import type { GamePlaytime, TagPlaytime } from '@/types/models';

import { StatisticsPanel } from './StatisticsPanel';

const shareChartConfig = {
  seconds: { label: 'Playtime', color: 'var(--chart-1)' }
} satisfies ChartConfig;

const tagsChartConfig = {
  hours: { label: 'Playtime', color: 'var(--chart-2)' }
} satisfies ChartConfig;

type ColoredBarProps = BarShapeProps & {
  payload?: { fill?: string };
};

function renderColoredBar(props: ColoredBarProps) {
  return (
    <Rectangle
      x={props.x}
      y={props.y}
      width={props.width}
      height={props.height}
      radius={props.radius}
      fill={props.payload?.fill ?? props.fill}
    />
  );
}

function shareTooltipRow(
  _value: unknown,
  _name: unknown,
  item: { payload?: PlaytimeShareSlice }
) {
  const slice = item.payload;
  return (
    <span className="flex w-full items-center justify-between gap-4">
      <span className="flex min-w-0 items-center gap-2">
        <span
          className="size-2.5 shrink-0 rounded-xs"
          style={{ backgroundColor: slice?.fill }}
          aria-hidden="true"
        />
        <span className="max-w-44 truncate text-muted-foreground">
          {slice?.label}
        </span>
      </span>
      <span className="shrink-0 font-mono font-medium text-foreground tabular-nums">
        {formatDuration(slice?.seconds ?? 0)} (
        {formatPercent(slice?.share ?? 0)})
      </span>
    </span>
  );
}

function tagTooltipRow(
  _value: unknown,
  _name: unknown,
  item: {
    payload?: {
      tag?: string;
      seconds?: number;
      gameCount?: number;
      fill?: string;
    };
  }
) {
  const payload = item.payload;
  const count = payload?.gameCount ?? 0;
  return (
    <span className="flex w-full flex-col gap-1">
      <span className="flex items-center gap-2 font-medium text-foreground">
        <span
          className="size-2.5 shrink-0 rounded-xs"
          style={{ backgroundColor: payload?.fill }}
          aria-hidden="true"
        />
        <span>{payload?.tag}</span>
      </span>
      <span className="font-mono text-muted-foreground tabular-nums">
        {formatDuration(payload?.seconds ?? 0)} · {count}{' '}
        {count === 1 ? 'game' : 'games'}
      </span>
    </span>
  );
}

function EmptyChart({ label }: { label: string }) {
  return (
    <p className="flex h-48 items-center justify-center text-center text-sm text-muted-foreground">
      {label}
    </p>
  );
}

export function PlaytimeShareChart({
  games,
  totalPlaytimeSeconds
}: {
  games: GamePlaytime[];
  totalPlaytimeSeconds: number;
}) {
  const navigate = useNavigate();
  const slices = playtimeShareSlices(games, totalPlaytimeSeconds, 5);

  return (
    <StatisticsPanel
      title="Playtime Share"
      description="How your reading time splits across titles"
    >
      {slices.length === 0 ? (
        <EmptyChart label="No playtime yet." />
      ) : (
        <div className="flex flex-col gap-4">
          <div className="relative mx-auto h-48 w-full max-w-52">
            <ChartContainer
              config={shareChartConfig}
              className="aspect-square h-full w-full"
            >
              <PieChart>
                <ChartTooltip
                  content={
                    <ChartTooltipContent
                      hideLabel
                      formatter={shareTooltipRow}
                    />
                  }
                />
                <Pie
                  data={slices}
                  dataKey="seconds"
                  nameKey="label"
                  innerRadius="58%"
                  outerRadius="88%"
                  paddingAngle={2}
                  cornerRadius={4}
                  strokeWidth={0}
                  onClick={(_data, index) => {
                    const target = slices[index];
                    if (target?.gameId) navigate(`/game/${target.gameId}`);
                  }}
                  className="[&_.recharts-pie-sector]:cursor-pointer"
                />
              </PieChart>
            </ChartContainer>
            <div className="pointer-events-none absolute inset-0 flex flex-col items-center justify-center text-center">
              <strong className="text-base font-semibold tabular-nums">
                {formatDuration(totalPlaytimeSeconds)}
              </strong>
              <span className="text-xs text-muted-foreground">Total</span>
            </div>
          </div>

          <ul className="space-y-1">
            {slices.map((slice) => {
              const row = (
                <>
                  <span
                    className="size-2.5 shrink-0 rounded-full"
                    style={{ backgroundColor: slice.fill }}
                    aria-hidden="true"
                  />
                  <span className="min-w-0 flex-1 truncate text-sm">
                    {slice.label}
                  </span>
                  <span className="shrink-0 text-xs text-muted-foreground tabular-nums">
                    {formatPercent(slice.share)}
                  </span>
                </>
              );

              return (
                <li key={slice.key}>
                  {slice.gameId ? (
                    <button
                      type="button"
                      className="flex w-full items-center gap-2.5 rounded-md px-2 py-1 text-left transition-colors hover:bg-muted/60 focus-visible:outline-2 focus-visible:outline-primary"
                      onClick={() => navigate(`/game/${slice.gameId}`)}
                    >
                      {row}
                    </button>
                  ) : (
                    <div className="flex items-center gap-2.5 px-2 py-1 text-muted-foreground">
                      {row}
                    </div>
                  )}
                </li>
              );
            })}
          </ul>
        </div>
      )}
    </StatisticsPanel>
  );
}

export function FavoriteTagsChart({ tags }: { tags: TagPlaytime[] }) {
  const items = tagChartItems(tags, 8);
  const chartHeight = Math.max(192, items.length * 36);

  return (
    <StatisticsPanel
      title="Favorite Tags"
      description="Tags weighted by the playtime of their games"
    >
      {items.length === 0 ? (
        <EmptyChart label="Play tagged games to see your favorite tags." />
      ) : (
        <ChartContainer
          config={tagsChartConfig}
          className="aspect-auto w-full"
          style={{ height: chartHeight }}
        >
          <BarChart
            data={items}
            layout="vertical"
            margin={{ top: 4, right: 16, left: 0, bottom: 4 }}
          >
            <CartesianGrid horizontal={false} />
            <XAxis
              type="number"
              tickLine={false}
              axisLine={false}
              allowDecimals={false}
              tickFormatter={(hours: number) => `${hours}h`}
            />
            <YAxis
              type="category"
              dataKey="shortLabel"
              tickLine={false}
              axisLine={false}
              width={112}
              interval={0}
            />
            <ChartTooltip
              cursor={{ fill: 'var(--muted)' }}
              content={
                <ChartTooltipContent hideLabel formatter={tagTooltipRow} />
              }
            />
            <Bar
              dataKey="hours"
              fill="var(--color-hours)"
              radius={[0, 4, 4, 0]}
              barSize={18}
              shape={renderColoredBar}
            />
          </BarChart>
        </ChartContainer>
      )}
    </StatisticsPanel>
  );
}
