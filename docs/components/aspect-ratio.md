# Aspect Ratio

Displays content within a desired ratio.

Rust port of the shadcn/ui Aspect Ratio. Source: [`aspect_ratio.rs`](../../crates/shadcn-rune/src/components/aspect_ratio.rs).

![Aspect Ratio](../screenshots/scenes/blocks.png)

_Shown in the `blocks` gallery scene (full page, click to open)._

## Usage

`AspectRatio::new(ratio)` takes width divided by height. It fills the width it is given and sets its own height.

```rust
use shadcn_rune::components::AspectRatio;

AspectRatio::new(16.0 / 9.0)
    .child(text("16:9"))
    .build()
    .radius(theme.radius_lg())
    .fill(theme.colors.muted)
```

## Examples

### Square

```rust
use shadcn_rune::components::AspectRatio;

AspectRatio::new(1.0).child(text("1:1")).build().fill(theme.colors.muted)
```

## Differences from React

(Radix's `AspectRatio`: a box whose height follows its width).

## API reference

### `AspectRatio`

| Method | Description |
|---|---|
| `new(ratio: f32) -> AspectRatio` | Creates it with the given arguments. |
| `child(child: El) -> Self` | Adds one child element. |
| `build() -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
