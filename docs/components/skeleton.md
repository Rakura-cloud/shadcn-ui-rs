# Skeleton

Port of the shadcn/ui [Skeleton](https://ui.shadcn.com/docs/components/skeleton) component. Source: [`skeleton.rs`](../../crates/shadcn-rune/src/components/skeleton.rs).

![Skeleton](../screenshots/scenes/display.png)

_Shown in the `display` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Skeleton};
```

## Usage

From the gallery (`examples/gallery/src/display.rs`):

```rust
Skeleton::new().class("h-5 w-full").build(theme)
```

## Notes

`animate-pulse` is Tailwind's 2 s opacity keyframes (1 → 0.5 → 1). The parser drops the class and
the component runs the same cycle through Rune's loop engine, which only requests frames while
the skeleton is visible.

## API

### `Skeleton`

A placeholder box in the theme's accent colour.

| Method | Description |
|---|---|
| `new() -> Skeleton` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
