import type { LucideIcon } from 'lucide-react';

import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';

export interface SegmentedTab<T extends string> {
  value: T;
  label: string;
  icon?: LucideIcon;
}

export function SegmentedTabs<T extends string>({
  tabs,
  value,
  onChange
}: {
  tabs: readonly SegmentedTab<T>[];
  value: T;
  onChange: (value: T) => void;
}) {
  const index = Math.max(
    0,
    tabs.findIndex((tab) => tab.value === value)
  );
  return (
    <Tabs value={value} onValueChange={(next) => onChange(next as T)}>
      <TabsList
        className="glassmorphism relative grid w-full overflow-hidden border-border/30 p-1 group-data-horizontal/tabs:h-12"
        style={{
          gridTemplateColumns: `repeat(${tabs.length}, minmax(0, 1fr))`
        }}
      >
        <span
          aria-hidden="true"
          className="pointer-events-none absolute inset-y-1 left-1 rounded-md border border-border/40 bg-background/90 shadow-xs transition-transform duration-300 ease-out motion-reduce:transition-none dark:border-white/10 dark:bg-secondary/60"
          style={{
            width: `calc((100% - 0.5rem) / ${tabs.length})`,
            transform: `translateX(${index * 100}%)`
          }}
        />
        {tabs.map(({ value: tabValue, label, icon: Icon }) => (
          <TabsTrigger
            key={tabValue}
            value={tabValue}
            className="relative z-10 transition-colors duration-300 data-active:border-transparent data-active:bg-transparent data-active:shadow-none dark:data-active:border-transparent dark:data-active:bg-transparent"
          >
            {Icon && <Icon className="relative z-20" />}
            <span className="relative z-20 truncate">{label}</span>
          </TabsTrigger>
        ))}
      </TabsList>
    </Tabs>
  );
}
