import { format } from 'date-fns';
import { CalendarIcon, X } from 'lucide-react';
import { useState } from 'react';

import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import {
  Popover,
  PopoverContent,
  PopoverTrigger
} from '@/components/ui/popover';

export function DatePicker({
  value,
  onChange,
  disabled = false
}: {
  value: string | null;
  onChange: (value: string | null) => void;
  disabled?: boolean;
}) {
  const [open, setOpen] = useState(false);
  const complete = value?.match(/^\d{4}-\d{2}-\d{2}$/u)?.[0];
  const selected = complete ? new Date(`${complete}T00:00:00`) : undefined;
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <div className="relative">
        <PopoverTrigger
          render={
            <Button
              type="button"
              variant="outline"
              className="w-full justify-start gap-2 pr-9 text-left font-normal"
              disabled={disabled}
            />
          }
        >
          <CalendarIcon className="size-4 opacity-70" />
          {selected ? format(selected, 'PPP') : value || 'Pick a date'}
        </PopoverTrigger>
        {value && !disabled && (
          <Button
            type="button"
            variant="ghost"
            size="icon-xs"
            aria-label="Clear selected date"
            className="absolute top-1/2 right-1 -translate-y-1/2"
            onClick={() => onChange(null)}
          >
            <X className="size-4 text-muted-foreground hover:text-destructive" />
          </Button>
        )}
      </div>
      <PopoverContent align="start" className="w-auto p-0">
        <Calendar
          mode="single"
          selected={selected}
          captionLayout="dropdown"
          onSelect={(date) => {
            onChange(date ? format(date, 'yyyy-MM-dd') : null);
            setOpen(false);
          }}
        />
      </PopoverContent>
    </Popover>
  );
}
