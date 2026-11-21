# Night shift 2

Everything is committed locally on `main` (nothing pushed). `git log --oneline 611e0a5..HEAD` lists the commits.

## Done

| Area | What changed |
|---|---|
| Slider | The thumb's `hover:ring-4` halo fades in over 150 ms |
| Input OTP | Blinking fake caret in the active slot (`caret-blink`, 1.25 s), after an Opus review: only the first empty slot has one |
| Sidebar | Group label fades 0.3 s on collapse; the Sidebar example in the docs had collapsed to 0 pt tall and is visible again |
| Input Group | A button in an addon is pulled out by 0.45rem (`InputGroupAddon::button`), addon text is `font-medium` (both seen in the React comparison) |
| Resizable | Arrow keys move a focused handle (10 % a press), `limits(min, max)` per panel |
| Carousel | `wrap(true)` is `opts.loop`: arrows, keys and swipes wrap |
| Calendar | `disabled(|date| ...)` dims days and takes no press |
| Accessibility | `scripts/a11y-audit.py` on all 59 site and 44 gallery scenes: one unnamed Switch (Getting started), fixed |
| Build | `scripts/web-build.sh` copies the build to `preview/<OUT>`, so the dev servers serve it (`PACKAGE=site OUT=site`) |
| Docs | Animation clips in `docs/animations/` (13 GIF + mp4), `docs/animations.md` updated, component docs and screenshots regenerated |

Opus reviewed the animation work and the new commits; its findings (OTP caret on every empty slot, sidebar fade timing, `OUT=web-site`, caret keyframes, unlinked clips) are fixed in `b175200`.

## Checked and fine

- Static comparison with the React gallery (all scenes, light): at close parity. The differences left are font widths (Rune text is about 1 % wider) and one 2.5 pt offset in the Card header badge, which comes from React's inline-flex baseline.
- Select and the menus move with the arrow keys, Enter picks.

## Not done, and how I'd do it

Each item says what is needed. "Rune" means the change is in `ref/rune`, which this repo does not own.

1. **Input focus ring timing** (150 ms in React, 3 frames here). Rune: a `focus_ring` that takes an `Anim`, or drawing the ring through `outline` whose colour already animates. Port side: pass the pair from `motion.rs`.
2. **OTP caret restart.** The caret blinks on the wall clock, so it can start hidden when focus arrives. Rune: a cycle that restarts when its element mounts.
3. **Navigation Menu content slide** between items (208 pt, `data-motion`). Needs the viewport to keep both contents mounted for one transition: Rune must keep the outgoing child while the incoming one enters. About a day in the port once that exists.
4. **Sonner** stacking (scale and offset of the toasts behind), swipe to dismiss, pause on hover. Port only, no Rune change: a stack of up to 3 toasts with `offset` and `scale` per depth, a drag handler, hover pause by the caller's timer. About a day.
5. **Slider halo growth** (React's ring also grows 0 to 4 pt): needs an animated outline width, Rune.
6. **Item as a link** with `[a]:hover:bg-accent/50` (100 ms): add `Item::on_press` and a hover fill. A few hours.
7. **Interaction depth, port only:**
   - Select and menus: typeahead and scroll to the active item.
   - Command: scroll to the active item, cmdk's scoring.
   - Calendar: caption dropdowns, week numbers, multiple months, arrow keys across months.
   - Chart: pie, radar, Y axis, stacked series, animation on data change.
   - Carousel: `basis-1/2` (several slides visible), finger-following drag, autoplay.
   - Resizable: collapsible panels.
   My order: Select/Command scrolling, Calendar dropdowns, Chart Y axis, Carousel basis.
8. **Textarea resize handle** (React shows the corner grip). Rune has no resizable text area; draw the grip only.
9. **Performance.** Opening a dialog costs about 0.5 s of main thread on the CPU painter (full-window redraw under the backdrop). The painter is in Rune. Option on the port side: draw the backdrop as one layer.
10. **Screen readers with an open modal**: Rune's hidden copy of the page is empty (Rune web shell).

## Not verified (needs you)

- A real iPhone: the keyboard fix, back swipe.
- Zen / Helium / Safari, and real WebGPU in a visible window.
- A real right click on the Context Menu in a browser.
- New this shift, only checked natively or by unit test: Carousel `wrap`, Calendar `disabled`, the sidebar label fade (the demo has no collapse toggle).
