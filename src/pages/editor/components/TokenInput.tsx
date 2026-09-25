import { Plus, X } from 'lucide-react';
import { useId, useState, type KeyboardEvent } from 'react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field';

export function TokenInput({
  label,
  hint,
  values,
  placeholder,
  onChange
}: {
  label: string;
  hint?: string;
  values: string[];
  placeholder: string;
  onChange: (values: string[]) => void;
}) {
  const [value, setValue] = useState('');
  const inputId = useId();
  const add = () => {
    const clean = value.trim();
    if (clean && !values.includes(clean)) onChange([...values, clean]);
    setValue('');
  };
  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Enter' || event.key === ',') {
      event.preventDefault();
      add();
    }
    if (event.key === 'Backspace' && !value && values.length > 0)
      onChange(values.slice(0, -1));
  };
  return (
    <Field>
      <FieldLabel htmlFor={inputId}>{label}</FieldLabel>
      {values.length > 0 && (
        <div className="flex flex-wrap gap-2">
          {values.map((item) => (
            <Badge key={item} variant="secondary" className="gap-1">
              {item}
              <Button
                type="button"
                variant="ghost"
                size="icon-xs"
                className="size-4 p-0"
                onClick={() =>
                  onChange(values.filter((existing) => existing !== item))
                }
                aria-label={`Remove ${item}`}
              >
                <X className="size-3" />
              </Button>
            </Badge>
          ))}
        </div>
      )}
      <div className="flex gap-2">
        <Input
          id={inputId}
          value={value}
          onChange={(event) => setValue(event.target.value)}
          onKeyDown={onKeyDown}
          placeholder={placeholder}
        />
        <Button
          type="button"
          variant="outline"
          size="icon"
          onClick={add}
          aria-label={`Add ${label.toLowerCase()}`}
        >
          <Plus />
        </Button>
      </div>
      {hint && <FieldDescription>{hint}</FieldDescription>}
    </Field>
  );
}
