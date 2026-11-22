# shadcn-rune

shadcn/ui components for the [Rune](https://github.com/anomalyco/rune) UI framework, styled with a Tailwind-like
class string. Runs native and in the browser (WebGPU canvas).

## Setup

`ref/` is not part of this repo. Clone the two upstream projects into it first, at the revisions
this port was made against (`Cargo.toml` patches Rune's vendored crates by path, so a newer Rune
may not build):

```sh
git clone https://github.com/anomalyco/rune ref/rune && git -C ref/rune checkout 09ab92a
git clone https://github.com/shadcn-ui/ui ref/ui && git -C ref/ui checkout e62c943
```

`ref/` is read-only: never edit it. Before changing code here, read [CONTRIBUTING.md](CONTRIBUTING.md).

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
PACKAGE=site scripts/web-build.sh                   # browser build in target/site, copied to preview/site (--watch does not copy)
python3 scripts/gen-docs.py                         # regenerate docs/ and the site's pages.rs
```

## Checks

```sh
scripts/check.sh    # generated docs up to date, tests (every docs snippet compiles), clippy, rustfmt
```

Other notes: [animations](docs/animations.md), [accessibility](docs/accessibility.md) (`scripts/a11y-audit.py`), the open work list in [night shift 2](docs/night-shift-2.md).

## Build (native)

```sh
cargo run -p gallery
# headless screenshot:
cargo run -p gallery -- --snap /tmp/buttons.png --scene buttons --theme light --size 980x900
```

## Build (web)

Requires the `wasm32-unknown-unknown` target and `wasm-bindgen-cli` at exactly the version in
`Cargo.lock` (0.2.129 today; the build script prints the command if it differs):

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.129 --locked
scripts/web-build.sh                      # output: target/web, copied to preview/web
scripts/serve.sh                          # https://localhost:8000 (scripts/serve.sh trust, once)
```

## Components

Docs: [Getting started](docs/getting-started.md), [Accessibility](docs/accessibility.md), then one page per component in [docs/README.md](docs/README.md).

One file per component in `crates/shadcn-rune/src/components/`: accordion, alert, alert_dialog, aspect_ratio, avatar, badge, breadcrumb, button, button_group, calendar, card, carousel, chart, checkbox, collapsible, combobox, command, context_menu, dialog, drawer, dropdown_menu, empty, field, hover_card, input, input_group, input_otp, item, kbd, label, menu, menubar, navigation_menu, pagination, popover, progress, radio_group, resizable, scroll_area, select, separator, sheet, sidebar, skeleton, slider, sonner, spinner, switch, table, tabs, textarea, toggle, toggle_group, tooltip.

## Adding a component

See [CONTRIBUTING.md](CONTRIBUTING.md#adding-a-component): the steps, and the rules the code follows.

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
| Variants | `hover:`, `focus-visible:`, `disabled:`, `dark:`, `has-[>svg]:`, `[&_svg...]:`; `data-[state=…]:` through `tw::with_state`, `aria-invalid:` through `tw::with_invalid` |

Unknown classes warn once in debug builds and never panic.
