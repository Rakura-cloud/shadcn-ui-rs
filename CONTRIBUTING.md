# Contributing

How this code is put together, the rules it follows, and why. Read it before you change
anything, whether you are a person or an AI agent (it is the instructions for both: `CLAUDE.md`
and `AGENTS.md` are local, untracked files here). Each rule comes from a bug or a tangle that was
found in this codebase and fixed.

## The one command

```sh
scripts/check.sh
```

It regenerates the docs and fails if that changed anything, runs every test (including a build of
every code block in `docs/src`), runs clippy on this repo's crates, and checks formatting
(`cargo fmt -p shadcn-rune -p gallery -p site`). Run it before every commit. It passes on a fresh
checkout; if it fails, the message says what to do.

## Where things are

| Path | What |
|---|---|
| `crates/shadcn-rune/src/components/<name>.rs` | One shadcn component per file, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/<name>.tsx` |
| `components/part.rs` | `part!`: a plain `<div className=…>` part in one line |
| `components/overlay.rs` | What popups share: `anchored`, `backdrop`, `docked`, `OpenOn` |
| `components/menu.rs` | The menu surface shared by Dropdown Menu, Context Menu and Menubar |
| `crates/shadcn-rune/src/tw/` | The Tailwind subset: `merge_classes`, `Style::parse`, `with_state`, `with_invalid` |
| `crates/shadcn-rune/src/motion.rs` | Every duration and curve, as the CSS they port |
| `crates/shadcn-rune/src/theme.rs` | The CSS variables (`theme.colors.*`, `radius_*()`, `invalid_ring()`) |
| `examples/gallery` | Every component in named scenes, for screenshots and manual checks |
| `examples/site` | The docs website; `pages.rs` is generated |
| `docs/src/*.md` | The docs you edit. `docs/components/`, `docs/README.md`, `docs/getting-started.md` are generated |
| `scripts/` | `check.sh`, `gen-docs.py`, `compare.sh` (React vs Rune screenshots), `web-build.sh`, `a11y-audit.py`, `motion-probe.py`, `colour-probe.py` |
| `ref/` | Upstream Rune and shadcn/ui, cloned at pinned revisions (README). **Read-only: never edit it.** |

## Rules for component code

### Port, don't invent

- Copy the TSX class strings character for character into `pub const *_CLASSES` and let the
  Tailwind subset turn them into a `Style`. When a class can't be expressed, write the Rune call
  by hand *next to a comment quoting the class* (`// \`absolute top-4 right-4\`…`). The comment is
  how the next person checks the port against shadcn.
- Keep shadcn's names in `snake_case`: props, variants, sizes, sub-component names.
- Each file starts with `//! shadcn/ui \`Name\`, ported from …` and, after a blank `//!` line, the
  differences from React. That text becomes the docs page's "Differences from React".

### Classes go through one path

- **Order:** base, variant, size, group (for example a ToggleGroup's item classes), then the
  caller's `class`, merged once with `merge_classes([...])`. The caller's class is always last, so it
  wins, as with `cn()`.
- **`class()` is the same one line everywhere:**
  `self.class = merge_classes([self.class.as_str(), class.as_ref()]);`. Something the component adds
  for its own reasons never goes through the public `class()`, or it would land after the caller's
  (ToggleGroup did that, and the caller's `px-1` lost). Give it its own slot in the merge.
- **`data-[state=…]:` variants:** run the merged string through `tw::with_state(classes, "checked")`
  (or `"on"`, `"selected"`, …). Do not strip or append state classes by hand. Four components did it
  four different ways before.
- **`aria-invalid:` variants:** `tw::with_invalid(classes, self.invalid)`, and say so to screen
  readers with `.invalid(self.invalid)` on the element. Parts that draw their ring by hand use
  `theme.invalid_ring()`.
- **Unsupported classes** are dropped by the parser, with a debug warning printed once per class.
  A warning means a real gap. When a class is deliberately not painted, add it to `is_ignored`
  (utilities) or the silent list in `Context::modifier` (variants) with a comment saying who
  supplies the style instead. Don't let warnings pile up: nobody reads 8,000 lines.
- `Style::apply` adds the border width to the padding (Rune draws borders inside the padding box).
  Padding you set afterwards must add `border_width` itself.

### Use what exists

- A plain `<div className=…>` part is `part!(box|text|line Name, CLASSES)`, not a hand-written
  builder. Note that `part!` lays children out by the `flex-row`/`flex-col` it parses (row by
  default), while a CSS block `div` stacks them; give a block part `flex flex-col`, or build it as a
  `col()` (see `CardContent`).
- Durations and curves come from `motion.rs` (`motion::css(s)`, `pair`, `holder`,
  `transition_curve(s)`, `TRANSITION`, `hover_transition`). A duration used more than once is a
  named `const` with a comment quoting the CSS it ports (`sheet.rs` `ENTER`/`LEAVE`, `sonner.rs`
  `DURATION`). Never repeat a literal like `0.4` in three places.
- Popups: `overlay::anchored` next to a trigger, `overlay::backdrop` under a modal panel,
  `overlay::docked` for a panel on a window edge. A press outside an open popup is its
  `El::modal(true, close)` dismiss, not a full-window press target: Rune dismisses the modal
  before anything else sees the press (a scrim under a Select never fired).

### State and callbacks

- The caller owns state: `open(bool)`, `value(..)`, `checked(bool)`, `pressed(bool)`, `sizes(..)`.
  Components never keep state of their own.
- Callbacks are generic over the app state, `on_*<S: 'static>(f: impl Fn(&mut S, …))`, stored
  type-erased and attached in `build`, and skipped when the control is disabled.
- Standard names: `on_open_change(bool)` for popups, `on_change(value)` for pickers,
  `on_toggle(bool)` for two-state controls, `on_close()` for modals, `on_press()` for links and
  buttons. A `*_tx` variant takes the **same** arguments plus `&mut Tx` (`on_toggle_tx(s, bool, tx)`).
- A builder flag takes its value: `fn disabled(bool)`, never a no-argument setter.

### Keys

- A component that mounts into the overlay `layer` takes `new(key)` and derives every key from it:
  `{key}-trigger`, `{key}-trigger-{value}`, `{key}-content`, `{key}-scrim`, `{key}-layer`.
- **Anything found by key** (`tx.focus(..)`, `scroll_into_view_in`, a popup anchor) must be scoped
  by the component's key, because Rune looks keys up across the whole window. Two Calendars on one
  page used to steal each other's arrow keys. Components that do this take a `.key(..)`
  (`Calendar`, `InputOTP`).
- Build a key format in **one** small function (`day_key`, `list_key`, `item_key`) and call it from
  both places that need it: the element and whatever looks it up.
- Leaf controls (`Input`, `Switch`, `Slider`, …) key their own root so focus survives siblings being
  inserted. Two of the same kind side by side get Rune's duplicate-key warning: re-key the built
  element, `Input::new().build(theme).key("email")`.

### Make misuse loud and impossible

- A numeric constant that mirrors a class string (a row height, an inset) is a named `const` *and*
  a test that parses the class and compares (`menu.rs` `the_height_estimate_matches_the_classes`,
  `select.rs` `heights_the_list_alignment_relies_on`). Then a class change can't silently break it.
- A builder call that only works in some combinations gets a `debug_assert!` whose message says
  what to call instead (`Calendar::build` with dropdowns, `ResizablePanelGroup::limits` before any
  panel, a menu item's `on_press` without `on_open_change`).
- Never panic in release on caller input. Ranges that may be empty are made safe first
  (`Slider` with `min > max`).
- No `bool` parameter whose meaning isn't obvious at the call site: use an enum (`OpenOn::Press`
  / `OpenOn::Hover`; two files used the same `bool` with opposite meanings).
- No closure with more than three positional arguments of the same type: pass a small struct
  (`carousel.rs` `Moves`).
- Work out derived values once in `build` and pass them down, instead of recomputing them in each
  handler.

### Accessibility

Every interactive element has a role, a name (`aria_label` or its text) and is `focusable` unless
disabled. A `focus_group` (menubar, tabs, radio group) needs one `focus_selected(true)` item, or
Tab skips the whole group. Natively, Space presses a focused control and Enter presses only rows
and links (macOS behaviour); in the browser Enter presses buttons too. `scripts/a11y-audit.py`
checks names and states for every scene.

## Docs

- Edit `docs/src/<slug>.md`: a description, `## Usage`, `## Examples`, with ```` ```rust ````
  blocks. Never edit `docs/components/*`, `docs/README.md`, `docs/getting-started.md` or
  `examples/site/src/pages.rs`; they say so in their first line.
- A block is an expression that ends in an `El`, `()` (a popup that builds into `layer`), a
  `Menu` or a `Theme`. In scope: `theme`, `layer`, `state`. Handlers are written
  `|s: &mut State| …` (the argument must be named `s` or `state`: the generator gives each example
  its own copy of every field by rewriting `s.field` to `s.field[id]`).
- The state fields come from `pub field: Per<T>` in `examples/site/src/lib.rs`. To add one, add the
  field and its `Per::new(..)` there; the generator and the compile test pick it up.
- Two calendars or OTP inputs on one page need their own `.key(..)`.
- Then `python3 scripts/gen-docs.py` (or just `scripts/check.sh`) and commit the source and the
  generated files together.

## Adding a component

1. Read `ref/ui/apps/v4/registry/new-york-v4/ui/<name>.tsx`. Copy `button.rs` as the template.
2. Create `crates/shadcn-rune/src/components/<name>.rs`; add `pub mod` and the `pub use` lines to
   `components/mod.rs` (sorted, one per line; alias generic names like `Variant as BadgeVariant`).
3. Tests in the file: `base_string_is_the_tsx_string`, the metrics shadcn's CSS gives
   (`resolved_style()` against pixel values), and every variant/size built in `Theme::light()`
   and `Theme::dark()`.
4. Gallery: a section (or a scene function plus a row in the `scenes` table in
   `examples/gallery/src/lib.rs`). For screenshots, a height row in `scripts/compare.sh` and the
   React side in `reference/src/App.tsx`.
5. Docs: `docs/src/<name-with-dashes>.md`, and a row in `SCENE` in `scripts/gen-docs.py` (the gallery
   scene its page shows, or `None`). A modal component's slug also goes in `MODAL` in
   `examples/site/src/lib.rs`.
6. Add the name to the component list in `README.md`. Run `scripts/check.sh`.

## Checking a change

- `scripts/check.sh` for the build, tests, docs and lints.
- **Pixels:** render every scene before and after and diff them. A refactor should change none.
  For example, snap `target/debug/gallery --list-scenes` and `target/debug/site --list-scenes`
  with `--snap out.png --scene NAME --theme light|dark --size 1000x900`, once from a worktree of the
  previous commit and once from yours, then `magick compare -metric AE -fuzz 3% a.png b.png null:`.
  This is how the review that produced these rules was checked.
- **Motion:** `--script f.json --at SECONDS --snap` freezes any moment (key names are capitalised:
  `Tab`, `Enter`, `Escape`, `Down`; `{"type":"type","text":" "}` types a space).
  `scripts/motion-probe.py` and `scripts/colour-probe.py` measure a transition against its CSS.
- **Browser:** `scripts/web-build.sh` (gallery) or `PACKAGE=site scripts/web-build.sh`, then
  `scripts/serve.sh` (`https://localhost:8000`). Without WebGPU the page paints on the CPU; check both
  when you can.

## Commits

One commit per component or topic, with a message that says what changed and why. No co-author or
tool trailers. Don't push unless the owner asks. Formatting-only commits go in
`.git-blame-ignore-revs` (`git config blame.ignoreRevsFile .git-blame-ignore-revs`).

## Known outliers

These break the rules above and are kept only to avoid churn. Don't copy them. Align one when you're
already changing that code (and update its docs examples):

- `Collapsible::new(open)` (others take `.open(bool)`); `MenuItem::destructive()`,
  `MenuItem::inset()`, `MenuSub::inset()` take no argument.
- `Accordion::on_toggle` always passes `Tx`; `Select::on_change` takes the open-change callback as a
  second closure; `Input::on_change` passes no value.
- `Dialog`, `AlertDialog`, `Drawer`, `Sheet` and `NavigationMenuLink` require a `Clone` closure for
  `on_close`/`on_press`; the rest wrap theirs in an `Rc`.
- `Button` stores its accessible name as `a11y_label`; everything else says `aria_label`.
- `ToggleGroup` always gives its items its own `variant` and `size` (React only does when the group
  sets one).
- `scripts/gen-docs.py` is dense, one-line Python. When you touch a part of it, leave that part
  readable.
