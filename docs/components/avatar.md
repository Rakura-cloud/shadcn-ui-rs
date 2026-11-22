# Avatar

An image element with a fallback for representing the user.

Rust port of the shadcn/ui Avatar. Source: [`avatar.rs`](../../crates/shadcn-rune/src/components/avatar.rs).

![Avatar](../screenshots/scenes/hovercard.png)

_The `hovercard` gallery scene, light theme._

## Usage

```rust
use shadcn_rune::components::{Avatar, AvatarFallback};

Avatar::new().child(AvatarFallback::new("CN").build(theme)).build(theme)
```

## Examples

### Sizes

```rust
use shadcn_rune::components::{Avatar, AvatarFallback, AvatarSize};

row()
    .gap(12.0)
    .child(Avatar::new().size(AvatarSize::Sm).child(AvatarFallback::new("SM").size(AvatarSize::Sm).build(theme)).build(theme))
    .child(Avatar::new().size(AvatarSize::Default).child(AvatarFallback::new("MD").build(theme)).build(theme))
    .child(Avatar::new().size(AvatarSize::Lg).child(AvatarFallback::new("LG").build(theme)).build(theme))
```

## Differences from React

`AvatarImage` is not ported: Rune's image pipeline loads and decodes asynchronously and needs a
bounded, ratio-aware box, which is more than the display set needs. An avatar is the fallback
circle with initials, or an app's own child.

## API reference

### `Avatar`

A circular avatar box. Put an `AvatarFallback` or an app child inside.

| Method | Description |
|---|---|
| `new() -> Avatar` | Creates it with shadcn's defaults. |
| `size(size: Size) -> Self` | The `size` prop. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Size`

`size` in the TSX file. The web writes the pixel sizes as `data-[size=…]` variants.

Variants: `Default`, `Sm`, `Lg`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |
| `points() -> f32` | Sets `points`. |

### `AvatarFallback`

The initials circle shown when no image is ready.

| Method | Description |
|---|---|
| `new(initials: impl Into<String>) -> AvatarFallback` | Creates it with the given arguments. |
| `empty() -> AvatarFallback` | Sets `empty`. |
| `size(size: Size) -> Self` | The `size` prop. |
| `initials(initials: impl Into<String>) -> Self` | Sets `initials`. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
