# shadcn-rune

shadcn/ui components for the [Rune](https://github.com/anomalyco/rune) UI framework, styled with a Tailwind-like
class string. Runs native and in the browser (WebGPU canvas).

## Setup

`ref/` is not part of this repo. Clone the two upstream projects into it first:

```sh
git clone https://github.com/anomalyco/rune ref/rune
git clone https://github.com/shadcn-ui/ui ref/ui
```

## Screenshots

Rune renders from the gallery (light theme):

| | |
|---|---|
| ![Dialog](docs/screenshots/components/dialogs.png) | ![Dropdown menu](docs/screenshots/components/dropdown.png) |
| ![Command](docs/screenshots/components/command.png) | ![Calendar](docs/screenshots/components/calendar.png) |
| ![Combobox](docs/screenshots/components/combobox.png) | ![Hover card](docs/screenshots/components/hovercard.png) |
| ![Sheet](docs/screenshots/components/sheet-right.png) | ![Menubar](docs/screenshots/components/menubar.png) |
| ![Sidebar](docs/screenshots/components/sidebar-floating.png) | ![Sonner](docs/screenshots/components/sonner-types.png) |
| ![Line chart](docs/screenshots/components/chart-line.png) | ![Area chart](docs/screenshots/components/chart-area.png) |

Real shadcn/ui (left) next to Rune (right), same layout and size:

![Dialog](docs/screenshots/compare/dialogs.png)
![Inset sidebar](docs/screenshots/compare/sidebar-inset.png)
![Bar chart](docs/screenshots/compare/chart.png)

## Docs site

The docs are also a website, built with these components (`examples/site`): sidebar, search palette, light and dark, a phone layout, and every example on the component pages built live above its code.

```sh
cargo run -p site                                   # native window
PACKAGE=site OUT=site scripts/web-build.sh      # browser build in target/site, copied to preview/site (--watch does not copy)
python3 scripts/gen-docs.py                         # regenerate docs/ and the site's pages.rs
```

## Checks

```sh
scripts/check.sh    # tests, clippy on this repo's crates, generated docs up to date
```

Other notes: [animations](docs/animations.md), [accessibility](docs/accessibility.md) (`scripts/a11y-audit.py`), the open work list in [night shift 2](docs/night-shift-2.md).

## Build (native)

```sh
cargo run -p gallery
# headless screenshot:
cargo run -p gallery -- --snap docs/screenshots/button-light.png --scene buttons --theme light --size 980x900
```

## Build (web)

Requires the `wasm32-unknown-unknown` target and `wasm-bindgen-cli` (0.2.128):

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli   # if missing
scripts/web-build.sh                      # output: target/web
```

## Components

Docs: [Getting started](docs/getting-started.md), [Accessibility](docs/accessibility.md), then one page per component in [docs/README.md](docs/README.md).

One file per component in `crates/shadcn-rune/src/components/`: accordion, alert, alert_dialog, aspect_ratio, avatar, badge, breadcrumb, button, button_group, calendar, card, carousel, chart, checkbox, collapsible, combobox, command, context_menu, dialog, drawer, dropdown_menu, empty, field, hover_card, input, input_group, input_otp, item, kbd, label, menu, menubar, navigation_menu, pagination, popover, progress, radio_group, resizable, scroll_area, select, separator, sheet, sidebar, skeleton, slider, sonner, spinner, switch, table, tabs, textarea, toggle, toggle_group, tooltip.

## Adding a component

1. Read the source in `ref/ui/apps/v4/registry/new-york-v4/ui/<name>.tsx`.
2. Create `crates/shadcn-rune/src/components/<name>.rs`; copy the exact class strings.
3. Use the same prop names in `snake_case`, same variants/sizes.
4. Add `pub mod <name>;` and `pub use <name>::...;` to `components/mod.rs` (one per line, sorted).
5. Add a scene in `examples/gallery/src/lib.rs`.
6. Add unit tests for the parser/merge if new classes are used.

## Tailwind subset (`shadcn_rune::tw`)

| Group | Classes |
|---|---|
| Layout | `flex`, `inline-flex`, `block`, `inline-block`, `grid`, `inline`, `hidden`, `flex-row`, `flex-col` |
| Alignment | `items-*`, `justify-*`, `gap-*` |
| Sizing | `w-*`, `h-*`, `size-*`, `min/max-w/h-*`, fractions, `full`, `[px]` |
| Spacing | `p*`, `m*` (and negatives), `px`, `[px]` |
| Radius | `rounded`, `rounded-*`, `rounded-[px]`, `rounded-full` |
| Borders | `border`, `border-*` (width/color) |
| Colors | `bg-*`, `text-*` (theme tokens + Tailwind palette + hex) with `/opacity` |
| Type | `text-xs..4xl`, `font-thin..black`, `font-sans/mono` |
| Effects | `shadow-xs/sm/md`, `opacity-*` |
| Variants | `hover:`, `focus-visible:`, `disabled:`, `dark:`, `has-[>svg]:`, `[&_svg...]:` |

Unknown classes warn in debug builds and never panic.
