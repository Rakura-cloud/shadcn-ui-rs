# Badge

Displays a badge or a component that looks like a badge.

Rust port of the shadcn/ui Badge. Source: [`badge.rs`](../../crates/shadcn-rune/src/components/badge.rs).

![Badge](../screenshots/scenes/display.png)

_Shown in the `display` gallery scene (full page, click to open)._

## Usage

```rust
use shadcn_rune::components::Badge;

Badge::new("Badge").build(theme)
```

## Examples

### Variants

```rust
use shadcn_rune::components::{Badge, BadgeVariant};

row()
    .gap(8.0)
    .child(Badge::new("Default").build(theme))
    .child(Badge::new("Secondary").variant(BadgeVariant::Secondary).build(theme))
    .child(Badge::new("Destructive").variant(BadgeVariant::Destructive).build(theme))
    .child(Badge::new("Outline").variant(BadgeVariant::Outline).build(theme))
    .child(Badge::new("Ghost").variant(BadgeVariant::Ghost).build(theme))
    .child(Badge::new("Link").variant(BadgeVariant::Link).build(theme))
```

### With an icon

```rust
use shadcn_rune::{components::{Badge, BadgeVariant}, icons};

Badge::new("Verified").variant(BadgeVariant::Secondary).icon(&icons::CIRCLE_CHECK).build(theme)
```

### Custom colors

Pass Tailwind classes with `class`. They are merged after the badge's own.

```rust
use shadcn_rune::components::Badge;

Badge::new("8").class("h-5 min-w-5 rounded-full bg-blue-500 px-1 text-white tabular-nums").build(theme)
```

## Differences from React

The class string is the TSX file's, in order (base, variant, consumer), so
`merge_classes` resolves overrides exactly as the web's `cn()` does. Layout uses Rune points
1:1 with CSS pixels.

## API reference

### `Badge`

A shadcn Badge. Build it with `Badge::build`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Badge` | Creates it with the given arguments. |
| `label(label: impl Into<String>) -> Self` | The text label. |
| `variant(variant: Variant) -> Self` | The `variant` prop. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `icon(icon: &'static Icon) -> Self` | Adds an icon. |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Variant`

`variants.variant` in the TSX file. The web also has `ghost` and `link`; this port covers the
four filled/outlined badges.

Variants: `Default`, `Secondary`, `Destructive`, `Outline`, `Ghost`, `Link`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |
