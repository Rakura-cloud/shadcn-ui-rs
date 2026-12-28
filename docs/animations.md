# Animations

What each component animates in the React version (`ref/ui/.../new-york-v4/ui/*.tsx`, tw-animate-css, Radix, Vaul, Embla, sonner, recharts) and how this port matches it.

## How CSS motion maps to Rune

- tw-animate-css `animate-in` / `animate-out` run **150 ms on `ease`** unless a `duration-N` or `ease-*` class says otherwise (`accordion-down` / `-up`: 200 ms `ease-out`). `fade-in-0`, `zoom-in-95`, `slide-in-from-top-2` (8 pt) are its keyframes.
- Rune's entrance and exit transitions are springs. A critically damped spring of duration D passes 10 / 50 / 90 % at 0.09 / 0.27 / 0.62 D; CSS `ease` passes them at 0.10 / 0.29 / 0.62 D. So the CSS duration is the spring's duration (`motion::css`). A spring can't start slowly, so `ease-in-out` and `linear` (Sheet, Sidebar) use the duration whose 90 % time matches.
- Hover fills, and the other colour changes Rune takes a timed curve for, use the CSS curve itself: `motion::TRANSITION_CURVE` is 150 ms `cubic-bezier(.4, 0, .2, 1)`, Tailwind's `transition-*` default.
- Rune fades every element it mounts or unmounts after the first frame. Where the React version has no animation class, the component sets `Transition::none()` (or `motion(Spring::NONE)` for layout), or `motion::swap()` when what it holds must not fade either.
- `crates/shadcn-ui-rs/src/motion.rs` holds these helpers. `cargo xtask motion-probe` and `cargo xtask colour-probe` measure what the native site really does (see below).

## Per component

| Component | React | Port |
|---|---|---|
| Accordion | content height 0 ↔ auto, 200 ms ease-out; chevron `rotate-180` 200 ms | Height clips and springs on 0.24 s with the items below following; the chevron turns over 200 ms (`El::icon_rotation`: a turned layer blanks the CPU painter) |
| Alert Dialog, Dialog | backdrop 150 ms fade; panel 200 ms fade + zoom 95 %; close button `opacity-70` → 100 % on hover, 150 ms | Same. Rune plays an exit only on the node that is removed, so the dialog's layer carries the zoom-out and holds while the panel zooms in |
| Badge, Card, Alert, Avatar, Aspect Ratio, Empty, Field, Kbd, Label, Separator, Pagination, Table (apart from the row hover), Textarea, Input Group | no animation beyond colour `transition-*` | n/a |
| Breadcrumb | link colour `transition-colors` | 150 ms hover tween |
| Button, Button Group | `transition-all` | Hover fill tweens 150 ms (it landed at once) |
| Calendar | day = ghost Button (`transition-all`); the month swaps in the frame | Hover tween 150 ms; no fade between months, and the cells' own fill changes in the frame |
| Carousel | Embla `duration: 25`: 50 / 90 % at 167 / 383 ms; `basis-1/2`, `loop` | Track spring 0.62 s (measured 150 / 384 ms); `per_view(n)`, `wrap(true)`; autoplay is the caller's timer |
| Chart | recharts mount animation: bars 400 ms, lines, areas and pies 1500 ms, on `ease`; a pie begins after 400 ms | Same times: bars rise from the axis, lines draw on, areas and pies fade in where recharts wipes an area and opens the slices (**gap**) (bars, Y axis, stacked bars, pie and donut). Not animated when data changes |
| Checkbox | indicator `transition-none`; shadow transition | Check, fill and border change in the frame |
| Code Block | floating actions `opacity-0 transition-opacity`, shown on `group-hover` and `focus-within` | Same, 150 ms; always in sight on a touch screen |
| Collapsible | no animation classes | Content shows and hides in the frame |
| Combobox, Command | Popover animation; list filter instant | Popover (150 ms) |
| Context Menu, Dropdown Menu, Menubar, Popover, Hover Card | `animate-in fade-in-0 zoom-in-95 slide-in-from-*-2` 150 ms; out is fade + zoom only; zoom about `--radix-*-transform-origin` | `motion::popup`: same, slide 8 pt on entry only (measured 90 % at 83 ms, CSS: 93 ms). Item check marks and radio dots show in the frame. Menubar has no `animate-out` and no `transition-*` on its triggers: it closes, and a trigger fills, in the frame. Hover Card opens after 700 ms and closes after 300 ms. Context Menu slides from the left, as Radix puts it to the right of the pointer |
| Select | `position="item-aligned"` by default: Radix sets no side, so no slide and the zoom is about the centre; check marks instant | Fade + zoom 95 % about the centre, 150 ms; check marks show in the frame |
| Drawer | Vaul `transform 0.5s cubic-bezier(.32,.72,0,1)`, the backdrop fades over the same | 0.3 s spring on both (passes 50 / 90 % where that curve does). Rune also fades every exit |
| Input, Textarea | `transition-[color,box-shadow]` focus ring | Ring appears within ~3 frames, not 150 ms (**gap**: Rune has no ring timing) |
| Navigation Menu | viewport `zoom-in-90` in, `zoom-out-95` out, no fade (Tailwind v4 has no `origin-top-center`: the origin is the centre); without a viewport `duration-200` fade + zoom 95 %; chevron `duration-300` rotate; content slides 208 pt between items | Viewport zoom (Rune fades every exit); one chevron turns over 300 ms (`El::icon_rotation`); on another item the old content slides out and the new one in, 208 pt, from the side it is on |
| Input OTP | fake caret `animate-caret-blink` 1.25 s | Caret in the active (first empty) slot (a `focus_fill` child), same keyframes; it shows only while the keyboard has focus there. **Gap**: it blinks on the wall clock, so it can start hidden when focus arrives (React restarts it at full opacity) |
| Progress | indicator `transition-all` | Width follows over 150 ms |
| Message Scroller | a new message has no animation class | It shows in the frame (`motion::swap`) |
| Questionnaire | choice `transition-colors`; its indicator has none | Border and fill 150 ms; the indicator changes in the frame |
| Radio Group | indicator has no animation | Dot shows in the frame |
| Resizable | none | Pane sizes follow the handle in the frame |
| Sheet | slide 500 ms in / 300 ms out `ease-in-out`, no fade on the panel; backdrop 150 ms | Springs 0.65 / 0.4 s. The panel leaves by its own size; a top or bottom one inside a pinned holder of its height. Rune also fades every exit, which the web version does not |
| Sidebar | `transition-[width] duration-200 ease-linear`; menu buttons have no colour transition; group labels `transition-[margin,opacity] duration-200` | 200 ms linear from `sidebar_trigger` (a width changed elsewhere follows on a 0.3 s spring); hover switches at once. The group label fades over 0.3 s (a linear 200 ms) but is not pulled up by `-mt-8`, so while it fades it overlaps the first menu button (**gap**) |
| Item | `[a]:transition-colors duration-100` hover | `Item::on_press` makes the link item: hover fill accent/50 tweened over 100 ms |
| Skeleton | `animate-pulse`: 2 s `cubic-bezier(.4,0,.6,1)` per half | 2 s, 12 stops per half, 60 fps |
| Slider | no transition on range and thumb; thumb `hover:ring-4` with `transition-[color,box-shadow]` | Follow the value in the frame; a 4 pt halo fades in over 150 ms on hover, not on keyboard focus (**gap**: React's ring also grows from 0 to 4 pt) |
| Sonner | `transform 400ms, opacity 400ms, height 400ms` on the default `ease` in from and out to the edge; others close the gap; the default collapsed stack, opened on hover; swipe right dismisses | Move + fade 0.4 s; the stack closes the gap on 0.4 s. `Toaster::stack` draws the collapsed stack (scale 5 % and 14 pt per toast behind), whose toasts move to their places while `hovered`; with `Toast::on_dismiss` a toast follows the finger and leaves to the right in 0.2 s. Pause on hover is the caller's, from `on_hover` |
| Spinner | `animate-spin` 1 s linear | Unchanged (already a 1 s rotation loop) |
| Switch | thumb `transition-transform`, track `transition-all` | 150 ms on both |
| Tabs | trigger `transition-all`; panel swaps instantly; line variant underline fades | Same (`motion::swap`): the panel shows in the frame, and what it holds keeps its own animations |
| Toggle, Toggle Group | `transition-[color,box-shadow]` | Hover tween 150 ms |
| Trace | chevron `rotate-90` with `transition-transform` | The chevron turns over 150 ms |
| Tooltip | `animate-in fade-in-0 zoom-in-95 slide-in-from-*-2`, delay 0 | Same as the popups |

## Clips

Native renders (light theme, 30 fps) in `docs/animations/`, each as `.gif` and `.mp4`: `dialog`, `sheet`, `drawer`, `popover`, `dropdown`, `select`, `context-menu`, `tooltip`, `accordion`, `switch`, `carousel`, `button-hover`, `sonner`. They show this port only, there is no React side by side.

## Measuring

```
cargo xtask motion-probe dialog "open=label:Open Dialog"           # opacity / position progress of what appears
cargo xtask motion-probe switch open=768,520 movers=1               # everything that moved because of the tap
cargo xtask colour-probe button button Button move:768,546 nth=1 px=736,534  # a drawn colour over time
```

Times are from the first frame the element shows, in ms, at 60 fps (one frame is 17 ms). A tap lands about 83 ms after its script time.

## Not verified

Everything above was measured in the native site, and the transitions were loaded in headless Firefox on the CPU painter (dialog, sheet, accordion, popover, chart painted). Not checked: real WebGPU, Safari, a phone, or the 60 fps feel next to the React site.
