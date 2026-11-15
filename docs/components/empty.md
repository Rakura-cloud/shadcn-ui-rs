# Empty

Port of the shadcn/ui [Empty](https://ui.shadcn.com/docs/components/empty) component. Source: [`empty.rs`](../../crates/shadcn-rune/src/components/empty.rs).

![Empty](../screenshots/scenes/blocks.png)

_Shown in the `blocks` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle};
```

## Usage

From the gallery (`examples/gallery/src/blocks.rs`):

```rust
EmptyMedia::new().variant(EmptyMediaVariant::Icon).icon(&INBOX).build(theme)
```

## Notes

Rune has no CSS inheritance, so the parent's `text-center` is written into the title and
description. `flex-1` is left off `Empty`: Rune's flex basis is zero, which collapses it in
an auto-height column; call `.grow(1.0)` on the built element where a bounded parent should
stretch it. Add `border` for the usual dashed outline: `Empty::new().class("border")`.

## API

### `MediaVariant`

Variants: `Default`, `Icon`.

| Method | Description |
|---|---|
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |

### `EmptyMedia`

The picture above an empty state's title.

| Method | Description |
|---|---|
| `new() -> EmptyMedia` | Creates it with shadcn's defaults. |
| `variant(variant: MediaVariant) -> Self` | The `variant` prop. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `icon(icon: &'static Icon) -> Self` | Adds an icon. |
| `child(child: El) -> Self` | Adds one child element. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
