import { ExternalLink } from 'lucide-react';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle
} from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';
import { api } from '@/lib/api';
import { GameTranslatorForm } from '@/pages/translator/components/GameTranslatorForm';

interface DialogProps {
  gameId: string;
  vndbLinked: boolean;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

export function GameTranslatorDialog({
  gameId,
  vndbLinked,
  open,
  onOpenChange
}: DialogProps) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="glassmorphism flex max-h-[85vh] flex-col gap-0 border-border/30 bg-popover/95 p-0 sm:max-w-2xl">
        <DialogHeader className="border-b border-border/40 p-6 pr-14">
          <DialogTitle>Translator Settings</DialogTitle>
          <DialogDescription>
            Per-game overrides. Changes apply immediately, even while the game
            runs.
          </DialogDescription>
        </DialogHeader>
        <div className="min-h-0 flex-1 overflow-y-auto p-6">
          {open && (
            <GameTranslatorForm gameId={gameId} vndbLinked={vndbLinked} />
          )}
        </div>
        <DialogFooter className="border-t border-border/40 px-6 py-4">
          <Button
            variant="outline"
            onClick={() => {
              onOpenChange(false);
              void api.openTranslatorSettings(gameId);
            }}
          >
            <ExternalLink /> Open in Window
          </Button>
          <Button onClick={() => onOpenChange(false)}>Done</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
