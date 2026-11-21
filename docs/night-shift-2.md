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

## Second pass (the six items)

| # | Item | Result |
|---|---|---|
| 1 | Select, menus, Command | Typeahead and arrow keys already worked (Rune's focus group); added: Command scrolls the active item into view, Select and menus scroll past 320 / 384 pt, the Command docs example reads and clears its active item (its arrows did nothing before) |
| 2 | Sonner | `Toaster::stack` (the collapsed stack opening on hover, `hovered` / `on_hover` from the caller), `Toast::on_dismiss` (swipe right past 45 pt, does not follow the finger). Pause on hover is the caller's: it stops its timer while `hovered` |
| 3 | Calendar | `caption_dropdowns` (month and year selects, `build_in`), `months(n)` side by side |
| 4 | Chart | `y_axis`, `stacked` bars, `ChartKind::Pie` with `donut` (no tooltip on a pie) |
| 5 | Carousel | `per_view(n)` (`basis-1/n`), `carousel_next_slide` for the caller's autoplay timer |
| 6 | Item, Textarea | `Item::on_press` is the link item with the 100 ms hover fill. The Textarea resize grip is left out on purpose: shadcn's `field-sizing-content` grows the box in Chrome and shows no grip (the one in the Firefox screenshot is the browser's default) |

Checked natively with screenshots: Command scrolling (a 14-item list), Select and menu scrolling, the collapsed Sonner stack, both calendar variants (picking Oct from the month list works), the Chart variants, two carousel slides and a Next press, the Item hover. Unit tests cover the index logic and that each builds.

## Still not done

1. **Input focus ring timing** (150 ms in React, 3 frames here). Rune: a `focus_ring` that takes an `Anim`.
2. **OTP caret restart** (the caret blinks on the wall clock): Rune cycle that restarts on mount.
3. **Navigation Menu content slide** between items: Rune must keep the outgoing content mounted while the incoming one enters.
4. **Slider halo growth**: an animated outline width, Rune.
5. **Sonner:** the stack does not animate between collapsed and open (the elements are different), and the toast does not follow the finger on a swipe.
6. **Select** opens a long list from the top, not at the selected item.
7. **Pie** has no tooltip, no radar chart, no stacked areas.
8. **Performance:** opening a dialog costs about 0.5 s of main thread on the CPU painter (Rune).
9. **Screen readers with an open modal**: Rune's hidden copy of the page is empty (Rune web shell).

## Not verified (needs you)

- A real iPhone: the keyboard fix, back swipe.
- Zen / Helium / Safari, and real WebGPU in a visible window.
- A real right click on the Context Menu in a browser.
- Only checked natively or by unit test: Carousel `wrap`, Calendar `disabled`, the sidebar label fade (the demo has no collapse toggle), the Sonner hover expansion and swipe, the Calendar dropdowns in a browser (only on the native build).
