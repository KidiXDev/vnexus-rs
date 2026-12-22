# Design

## Context

The phone already sends any virtual-key code, and Xenon filters keys on the PC. The PC keyboard and controller remapping therefore need no protocol or PC change.

## Decisions

- **No Alt or Windows key on the PC keyboard.** Xenon refuses system keys unless `allowSystemKeys` is on, and it is off by default. Keys that do nothing would be worse than missing ones.
- **The video shrinks above the keyboard.** Visual novels put their text at the bottom, so a keyboard drawn over the picture would hide it.
- **One panel at a time.** The input drawer, the walkthrough drawer and the PC keyboard share the space around the video. Two at once would leave the picture too small.
- **The controller layout is one per phone.** It belongs to the controller, not to a PC. It is stored in the `stream_ui` preferences and holds only changed buttons, so later default changes still reach users.
- **A held button keeps the action it was pressed with.** Remapping while a button is down releases the old key, so no key stays stuck on the PC.

## Risks

- Analog triggers and a real stream were not available during development. Task 1.5 covers them.
