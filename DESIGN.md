---
name: VNexus website
description: Marketing site for the VNexus visual novel launcher, dressed in the desktop app's own skin.
colors:
  navy-ground: "oklch(11.5% 0.022 252)"
  navy-panel: "oklch(15.5% 0.024 250)"
  navy-panel-raised: "oklch(19.5% 0.026 250)"
  mist-foreground: "oklch(92% 0.008 240)"
  slate-muted: "oklch(72% 0.015 245)"
  vnexus-blue: "oklch(62.8% 0.22 255)"
  vnexus-blue-wash: "oklch(62.8% 0.22 255 / 16%)"
  vnexus-blue-ink: "oklch(78% 0.14 250)"
  primary-foreground: "oklch(100% 0 0)"
  hairline: "oklch(70% 0.02 245 / 12%)"
  hairline-strong: "oklch(70% 0.02 245 / 24%)"
  focus-ring: "oklch(68% 0.2 255)"
  signal-green: "oklch(76% 0.15 160)"
  amber-warning: "oklch(80% 0.14 75)"
typography:
  display:
    fontFamily: "'Inter Variable', Inter, 'Segoe UI', sans-serif"
    fontSize: "clamp(2.75rem, 5.4vw, 4.4rem)"
    fontWeight: 780
    lineHeight: 1.02
    letterSpacing: "-0.035em"
    fontFeature: "'cv11', 'ss01'"
  headline:
    fontFamily: "'Inter Variable', Inter, 'Segoe UI', sans-serif"
    fontSize: "3rem"
    fontWeight: 780
    lineHeight: 1.02
    letterSpacing: "-0.035em"
  title:
    fontFamily: "'Inter Variable', Inter, 'Segoe UI', sans-serif"
    fontSize: "1.125rem"
    fontWeight: 600
    lineHeight: 1.4
    letterSpacing: "-0.025em"
  body:
    fontFamily: "'Inter Variable', Inter, 'Segoe UI', sans-serif"
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.625
  body-small:
    fontFamily: "'Inter Variable', Inter, 'Segoe UI', sans-serif"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.625
  label:
    fontFamily: "'Inter Variable', Inter, 'Segoe UI', sans-serif"
    fontSize: "0.75rem"
    fontWeight: 500
    lineHeight: 1.33
  numeral:
    fontFamily: "'Inter Variable', Inter, 'Segoe UI', sans-serif"
    fontSize: "2.25rem"
    fontWeight: 700
    letterSpacing: "-0.025em"
    fontFeature: "'tnum'"
rounded:
  sm: "8px"
  md: "10px"
  lg: "12px"
  xl: "16px"
  pill: "9999px"
spacing:
  tile-gap: "20px"
  tile-pad: "24px"
  control-gap: "6px"
  gutter: "32px"
  section: "112px"
components:
  button-primary:
    backgroundColor: "{colors.vnexus-blue}"
    textColor: "{colors.primary-foreground}"
    typography: "{typography.title}"
    rounded: "{rounded.xl}"
    padding: "14px 24px"
  button-primary-compact:
    backgroundColor: "{colors.vnexus-blue}"
    textColor: "{colors.primary-foreground}"
    rounded: "{rounded.lg}"
    padding: "8px 14px"
  button-outline:
    backgroundColor: "transparent"
    textColor: "{colors.mist-foreground}"
    rounded: "{rounded.xl}"
    padding: "14px 24px"
  button-outline-hover:
    backgroundColor: "{colors.navy-panel-raised}"
  toggle-chip:
    backgroundColor: "transparent"
    textColor: "{colors.slate-muted}"
    typography: "{typography.label}"
    rounded: "{rounded.lg}"
    padding: "6px 10px"
  toggle-chip-pressed:
    backgroundColor: "{colors.vnexus-blue-wash}"
    textColor: "{colors.vnexus-blue-ink}"
  segmented-track:
    backgroundColor: "{colors.navy-panel-raised}"
    rounded: "{rounded.lg}"
    padding: "2px"
  segmented-option-selected:
    backgroundColor: "{colors.navy-panel}"
    textColor: "{colors.mist-foreground}"
    typography: "{typography.label}"
    rounded: "{rounded.md}"
    padding: "4px 10px"
  search-field:
    backgroundColor: "{colors.navy-ground}"
    textColor: "{colors.mist-foreground}"
    rounded: "{rounded.lg}"
    padding: "10px 12px"
  tile:
    backgroundColor: "{colors.navy-panel}"
    rounded: "{rounded.xl}"
    padding: "{spacing.tile-pad}"
  tag-pill:
    textColor: "{colors.mist-foreground}"
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    padding: "4px 10px"
---

# Design System: VNexus website

## Overview

**Creative North Star: "The App's Own Skin"**

The site wears the desktop app instead of describing it. Deep navy panels with hairline borders sit on a darker navy ground, and every interactive piece is a working copy of an app control: segmented tabs, pill tags, the search field, the translator overlay. The page reads as a board of small live demos, each tile a panel the visitor can touch.

Color stays quiet so state can speak. VNexus blue marks the primary action and the active state of a control, nothing else. Inter carries everything, set heavy and tight for display and plain for reading, with tabular numerals wherever a number counts or ticks. The site is dark only.

Around the board, the page borrows the grammar of a visual novel: headlines crawl in like dialogue and end on a bobbing next cue, Japanese glosses sit over key words like ruby, vertical tategaki lines run in the gutters, screentone dots shade the scenes, and scene changes use a VN rule wipe. The closing call to action is a whole scene: a dialogue box with a name plate, and the downloads as choices.

Motion is short and functional inside the board. State changes cross-fade with a 6px rise on an exponential ease-out, and the board reveals once on first view, staggered by row. Reduced motion collapses all of it.

**Key Characteristics:**
- Navy ground, navy panels, hairline borders, no glass.
- One blue for action and active state, plus soft scene light behind the hero and the phone demo.
- Visual novel motifs as the decoration layer, never inside the demos.
- Inter only, display at weight 780 with -0.035em tracking.
- Real controls instead of illustrations of controls.
- Tabular numerals for playtime, counts and versions.

## Colors

A near-monochrome navy ladder with a single saturated blue and two quiet status hues. All values are OKLCH and live as custom properties in `website/src/index.css`. The site is dark only, so there is one set.

### Primary
- **VNexus Blue** (vnexus-blue): the Download buttons, the Next line button, the Play button, the focus ring family, the caret and the text selection tint. It also carries a soft glow under the two large Download calls to action.
- **Blue Wash** (vnexus-blue-wash) with **Blue Ink** (vnexus-blue-ink): the pressed state of toggle chips, hover fill on icon buttons and suggestion chips, search highlight marks, step number discs, and the folder paths in the data panel.

### Neutral
- **Navy Ground** (navy-ground): page background, and the inset background of fields and the code block.
- **Navy Panel** (navy-panel): tiles and the data panel. Full sections such as the board and Get Started use it at 40% over the ground to band the page.
- **Raised Navy** (navy-panel-raised): segmented control tracks, the playtime readout well, suggestion chips, outline button hover.
- **Mist** (mist-foreground): headings and primary text.
- **Slate** (slate-muted): descriptions, notes, inactive control labels, placeholders.
- **Hairline** and **Strong Hairline** (hairline, hairline-strong): panel borders and dividers use the faint one. Outline buttons, fields, toggles and inactive tags use the strong one.

### Status
- **Signal Green** (signal-green): counting, copied, and log prompts.
- **Amber** (amber-warning): idle state and spoiler-level tags.

### Named Rules
**The Blue Means Go Rule.** Blue appears only on the primary action and on the active or pressed state of a control. Headings and section backgrounds never take it. The exceptions are the scene light behind the hero screenshot and the phone demo (`--scene-blue`, `--scene-violet`, `--scene-dusk` radial glows), the next cue that ends a text crawl, and the faint blue of Japanese glosses (`--gloss`).

**The Dark Only Rule.** The site is dark only. Every color is a token in `:root`. Hard-coded colors are allowed only inside surfaces that depict a game window or a Discord status card.

## Typography

**Display Font:** Inter Variable (with Inter, Segoe UI, sans-serif)
**Body Font:** Inter Variable
**Label/Mono Font:** Inter for labels, the browser monospace stack for paths and commands

**Character:** One family doing all the work, heavy and compressed at the top, neutral and roomy below. Stylistic sets cv11 and ss01 are on globally.

### Hierarchy
- **Display** (780, clamp up to 4.4rem, 1.02): the hero headline only.
- **Headline** (780, 2.25rem rising to 3rem, 1.02): section headings. The closing call to action rises to 3.75rem.
- **Title** (600, 1.125rem, tight tracking): tile headings. Plain 1.5rem bold is used for the FAQ heading.
- **Body** (400, 1rem, 1.625): section lede paragraphs. The hero offer uses 1.125rem. Keep to about 36rem.
- **Body small** (400, 0.875rem, 1.625): tile descriptions, FAQ answers, list rows. Capped at prose width.
- **Label** (500, 0.75rem): control text, chips, notes and counters. Sentence case, no tracking changes.
- **Numeral** (700, 2.25rem, tabular): the live playtime clock.

### Named Rules
**The Counting Rule.** Any number that changes or is compared (time, counts, line numbers, versions) uses tabular numerals.

**The Sentence Case Rule.** Headings, labels and buttons are sentence case. Nothing on the site uses uppercase tracked labels.

## Layout

A 1280px container with 16, 24 and 32px side gutters at mobile, sm and lg. Desktop composition runs on a 12-column grid split 5 and 7: copy in five columns, the working artifact in seven. The hero, the board header, Local First and Get Started all use that split.

The board is a 12-column grid with 20px gaps (16px below lg). The translator tile spans seven columns and two rows, and search and spoilers take five. Below that, playtime (5) sits beside Discord (7), then launch, screenshots and backup split into thirds. It falls to two columns at md and one column on mobile.

Sections breathe at 80px vertical padding, 112px from sm up. Alternate sections band with the panel color at 40% and a hairline top border. Inside tiles the rhythm is 20 to 24px padding, 6px between chips, 12 to 16px between control groups.

## Elevation & Depth

Depth is mostly tonal: ground, panel, raised panel, each a few lightness points apart, separated by hairlines. One shared shadow token gives panels a soft floor, and it is deep and diffuse rather than visible as an edge.

### Shadow Vocabulary
- **Panel shadow** (`var(--shadow)`, dark: `0 1px 2px oklch(0% 0 0 / 30%), 0 20px 48px -20px oklch(0% 0 0 / 70%)`): tiles, the data panel, the hero screenshot frame.
- **Primary glow** (`0 8px 24px -8px var(--primary)`): the two large Download for Windows buttons only.
- **Selected segment** (Tailwind `shadow-sm`): the selected option in segmented controls and view tabs.

### Named Rules
**The Tonal Step Rule.** Lift a surface by moving one step up the navy ladder, not by adding a new shadow.

## Shapes

Soft rectangles throughout, derived from a 12px base radius. Panels and tiles use 16px, large buttons and the screenshot frame 16px, controls and fields 12px, segment options 10px. Tags, glossary chips, status dots and step discs are full pills or circles. Borders are always 1px hairlines.

## Components

### Buttons
- **Shape:** generously rounded (16px) at hero size, 12px when compact.
- **Primary:** VNexus Blue with white semibold text and a leading icon. Large: 14px by 24px. Compact: 8px by 14px.
- **Hover / Focus:** brightness lifts by 10%, large ones press down 1px when active. Focus is the global 2px ring at 2px offset.
- **Outline:** strong hairline border, foreground text, fills with raised navy on hover. Always paired beside a primary.
- **Icon button:** 36px square, slate icon, fills with blue wash on hover.

### Chips
- **Toggle chip:** 12px radius, strong hairline, slate label with an optional 14px icon. Pressed turns to blue wash, blue ink and a half-strength blue border. Uses `aria-pressed`.
- **Tag pill:** full pill, 12px text. Neutral tags take a strong hairline. Spoiler tags take amber. Hidden tags blur 4px on raised navy.
- **Suggestion chip:** 10px radius, raised navy fill, turns blue wash on hover.

### Cards / Containers
- **Corner Style:** 16px.
- **Background:** navy panel.
- **Shadow Strategy:** panel shadow (see Elevation).
- **Border:** 1px hairline.
- **Internal Padding:** 20px, 24px from sm up. Tile order is title, description, live demo, then a small note that states what is sample data.

### Inputs / Fields
- **Style:** navy ground inset, strong hairline, 12px radius, leading slate icon, 14px text.
- **Focus:** the border turns VNexus Blue. The native outline is suppressed only inside the field because the border carries focus.

### Navigation
Sticky 64px bar on the page ground. A hairline appears and the bar goes 95% opaque once the page scrolls. Links are slate 14px medium, turning foreground on hover. The right cluster is GitHub and a compact primary Download. Below md, a menu button opens a stacked list with a full-width Download.

### Segmented Control
The app's own tab switcher. A raised navy track with 2 to 4px inset, options in slate, the selected option on navy panel with a small shadow. Used for app views in the hero and spoiler levels on the board, with tab or radio semantics.

### Translator Overlay
The signature tile. A game scene stage (always dark) carries a hooked-status line, a vertical Japanese scene title at 25% white, and the overlay card: near-black at 88% with a 15% white border, original line above a divider, streamed LLM line, optional second provider line, and glossary pills. Click-through mode drops the card to 55% and removes its shadow. Provider names are tinted labels, never badges.

### Phone Demo
The phone section sits right under the hero because streaming is the second reason to install. It opens with real VNexus Play screenshots composed as three phones over the scene light. Below them, a landscape demo phone (black, 28px radius) shows the streamed game, a Library button that returns to the phone's library, and one side panel at a time: walkthrough, translation or controller. The segmented control below it picks the panel. Taps leave a white ring, as in the app. The phone picture and the README banner are both rendered from `website/og/vnexus-play.html` (`#phones` gives the phones alone on a transparent ground).

### Discord Status Card
A neutral dark status card (no Discord logo) previewing Rich Presence: avatar and name, then the cover with the VNexus icon badge, "VNexus", "Playing {title}", and a ticking elapsed time. Toggle chips mirror the app's per-game settings: share the game, show the cover.

### Visual Novel Motifs
All of these are classes in `website/src/index.css`. They decorate the page around the board and never appear inside a demo tile.
- **Text crawl** (`CrawlText`, `data-crawl`): headline characters fade in from a 6px blur, 22ms apart. A small blue triangle (`NextCue`) ends the last line and bobs like a VN click-to-continue cue. The hero plays on load. The closing scene waits for view through `useReveal`. Screen readers get the plain sentence through `sr-only`.
- **Gloss** (`.gloss`): a Japanese translation of one word set like ruby above it, 0.22em, wide tracking, `--gloss` ink, fading in after the crawl. Use one or two per headline, never on body text.
- **Tategaki** (`.tategaki`): vertical Japanese in a mincho face, outlined at 15%, never filled. In the hero it sits in the page gutters from 1400px (`.rail`, drifting up on scroll), and in the closing scene it sits at the right. Lines used: 積みゲーを、崩そう。 and 物語は、ここから。
- **Screentone** (`.screentone`): manga dot shading, 7px grid, always faded out with a mask. Used behind the hero, behind the data panel, and across the closing scene.
- **Rule wipe** (`.wipe-in`, `.rule-wipe`): a soft diagonal mask sweep, the VN engine scene transition. It plays when the hero screenshot changes, and section headings wipe in on scroll where scroll-driven animations exist.
- **Dialogue box and choices**: the closing scene. A navy box at 85% with a double inner rule, a name plate tab with the app icon, and the links as stacked choice bars that slide in after the crawl and nudge right on hover.

## Do's and Don'ts

### Do:
- **Do** build demos from real controls (segmented tabs, toggle chips, search field) with real ARIA states.
- **Do** keep the 5 and 7 column split for copy beside an artifact.
- **Do** use tabular numerals for anything that counts.
- **Do** cross-fade state changes with a 6px rise over 320ms on `cubic-bezier(0.16, 1, 0.3, 1)`.
- **Do** label sample data in a tile note.
- **Do** define every new color as a token in `:root`.

### Don't:
- **Don't** use VNexus blue for headings or section fills, or for decoration beyond the scene light, next cue and glosses.
- **Don't** use glass, backdrop blur or gradient panels. The surfaces are the app's flat navy.
- **Don't** put visual novel motifs inside the demo tiles. The demos stay copies of the real app.
- **Don't** add uppercase tracked kickers or eyebrows above headings.
- **Don't** invent stats, user counts or testimonials.
