# Separator

Visually or semantically separates content.

Rust port of the shadcn/ui Separator. Source: [`separator.rs`](../../crates/shadcn-rune/src/components/separator.rs).

![Separator](../screenshots/scenes/display.png)

_Shown in the `display` gallery scene (full page, click to open)._

## Usage

```rust
use shadcn_rune::components::Separator;

Separator::new().build(theme)
```

## Examples

### Vertical

Vertical separators need a height from their parent.

```rust
use shadcn_rune::components::{Separator, SeparatorOrientation};

row()
    .h(20.0)
    .gap(16.0)
    .items_center()
    .child(text("Blog"))
    .child(Separator::new().orientation(SeparatorOrientation::Vertical).build(theme))
    .child(text("Docs"))
```

## Differences from React

The TSX picks its size with `data-[orientation=…]` variants; this port takes the orientation as
a builder argument instead, which is the same choice Rune's own `Divider` makes.

## API reference

### `Separator`

A 1 pt rule in the theme's border colour.

| Method | Description |
|---|---|
| `new() -> Separator` | Creates it with shadcn's defaults. |
| `orientation(orientation: Orientation) -> Self` | `horizontal` or `vertical`. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Orientation`

`orientation` in the TSX file.

Variants: `Horizontal`, `Vertical`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |
