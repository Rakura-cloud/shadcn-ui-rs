# Night report

Work on the issues in `docs/to-be-fixe.txt`. Everything is committed locally on `main`; nothing was pushed.
Run `git log --oneline 5a3fafe..HEAD` for the commits.

## How things were tested

- **Native**: `target/debug/site --scene <page> --script ... --tree ...` for clicks, typing, drags and hover, reading the accessibility tree and screenshots.
- **Real browser engine**: the web bundle in headless Firefox (what Zen is built on) with the CPU painter, driven by WebDriver BiDi with a real mouse and keyboard, a screenshot per step and a main-thread stall meter.
- **All 55 pages** were loaded in Firefox one after another: each paints, none stalls more than ~100 ms.
- Not available here: Zen itself, Helium, an iPhone, WebGPU in a visible window.

## Root causes found

1. **A blank page without WebGPU.** Rune's CPU painter (used by any browser without WebGPU, such as Zen on Linux) refuses a frame that contains a rotated layer and keeps the last frame, so the canvas stayed black. Accordion (chevron), Navigation Menu (chevron), Resizable (grip), Carousel (vertical arrows) and Tooltip (arrow) rotated elements. They now swap an icon or draw a shape (commits `Accordion:`, `NavigationMenu:`, `Resizable:`, `Carousel:`, `Tooltip:`).
2. **"Freezes the website".** Several docs examples were hard-coded open (`.open(true)`). An open Rune modal or popup makes the whole window ignore input, so the page was dead on arrival. Affected: Alert Dialog, Dialog, Sheet, Drawer, Popover, Hover Card, Tooltip, Dropdown, Select, Combobox, Getting started, Sidebar. Each example is now closed until its trigger opens it.
3. **Examples that could not change.** Many examples showed a constant (`.checked(true)`, `.value(Some("next"))`, `.at(None)`) and a handler that wrote to state nobody read. They now read the state they write.
4. **Shared state.** Examples on one page shared fields, so a toggle in one moved another. Every example now has its own state (`Per<T>` in `examples/site/src/lib.rs`; `scripts/gen-docs.py` rewrites `state.x` to `state.x[ID]`).
5. **Navigation Menu triggers received no clicks or hover**: an element with no fill was not hit-testable. Closed triggers now have a transparent fill (component fix).

## Your list

| # | Item | Result |
|---|------|--------|
| 1 | Accordion page does not load | Fixed (cause 1). Loads in Firefox; items open and close, one at a time. |
| 2 | Calendar month arrows | Fixed (shown month and selection are state). Checked natively. |
| 3 | Carousel shows one element | Fixed: slides are square cards at the carousel width, arrows move them, vertical variant uses up/down arrows. Checked natively and in Firefox. |
| 4 | Checkbox | Fixed (cause 3). Checked natively and in Firefox. |
| 5 | Collapsible | Fixed, and rewritten like the React example (header with a chevrons button, bordered items). Checked natively and in Firefox. |
| 6 | Combobox | Fixed (cause 2). Opens, picks, closes, no freeze. Firefox. |
| 7 | Context menu | Docs now closed by default with a 300x150 target area. The menu was drawn offset by the preview box, off screen; it now opens at the pointer (native screenshot checked). **Not confirmed in a browser**: a scripted right click in headless Firefox does not open it (the event order there is pointerdown, contextmenu, pointerup). Please try a real right click. |
| 8 | Dropdown menu | Fixed (cause 2). Opens, closes (Escape, outside), checkbox, radio and submenu items hold state. Firefox. |
| 9 | Input OTP | Typing works (native and Firefox). |
| 10 | Menubar | Opens, switches menus, closes. Firefox. |
| 11 | Navigation menu | Fixed (cause 5), content now matches the React example. Native; Firefox click verified earlier in the run. |
| 12 | Popover | Fixed (cause 2). Opens, the Width field takes typing. Firefox. |
| 13 | Radio group | Fixed (cause 3); three options like React. Native. |
| 14 | Resizable | Fixed: panes had no size, sizes were not kept. Three examples as in React, nested groups, drag verified natively. |
| 15 | Select | Fixed (cause 2). Picks and shows the value. Firefox. |
| 16 | Sonner | Now a "Show Toast" button; the toast rises at the bottom right of the window and closes itself after 4 s. Firefox. |
| 17 | (missing from the list) | — |
| 18 | Interactivity overall | Also switched to state: Switch, Label, Toggle, Toggle Group, Slider, Tabs, Pagination. |
| 19 | Scrolling | The sidebar did not scroll with the wheel in a browser: its items were real links, and a link takes the wheel from the canvas. They are plain buttons now (the phone sheet already was). The sidebar scrolls the current page's entry into view when a page opens (deep links like `#/tooltip` showed it below the fold). A page opens at the top. Wheel scrolling works in Firefox. |

Also: Alert Dialog, Dialog, Sheet and Drawer draw over the whole window (their modal makes the window inert, so a preview box could leave the buttons off screen), and anchored popups keep one preview-box height open or closed.

## Not fixed or not verified

- **Context menu in a browser** (see above).
- **iPhone keyboard and back-swipe**: still untested on a real phone.
- **Screen readers and modals**: while a dialog or menu is open Rune's hidden screen-reader copy of the page is empty (Rune web shell, not this repo).
- **Opening a dialog costs about 0.5 s of main thread** with the CPU painter (a full-window redraw under the backdrop).
- Hover card and tooltip animate slowly in headless Firefox (CPU frames are slow there); they reach their final state.
- I could not test Zen or Helium directly; Chromium has WebGPU so it takes the GPU path, which I only exercised in short runs.

## Handy

- `scripts/serve.sh` serves `preview/` over HTTPS on :8000 and prints the addresses.
- `PACKAGE=site OUT=site scripts/web-build.sh` builds the site and copies it to `preview/site/`.
