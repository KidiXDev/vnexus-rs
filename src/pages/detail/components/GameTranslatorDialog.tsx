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
      <DialogContent className="glassmorphism max-h-[85vh] overflow-auto border-border/30 bg-popover/95 sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>Translator settings</DialogTitle>
          <DialogDescription>
            Per-game overrides. Changes apply immediately, even while the game
            runs.
          </DialogDescription>
        </DialogHeader>
        {open && <GameTranslatorForm gameId={gameId} vndbLinked={vndbLinked} />}
        <DialogFooter>
          <Button
            variant="ghost"
            onClick={() => {
              onOpenChange(false);
              void api.openTranslatorSettings(gameId);
            }}
          >
            <ExternalLink /> Open in window
          </Button>
          <Button onClick={() => onOpenChange(false)}>Done</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
