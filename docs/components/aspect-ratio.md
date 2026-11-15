# Aspect Ratio

Port of the shadcn/ui [Aspect Ratio](https://ui.shadcn.com/docs/components/aspect-ratio) component. Source: [`aspect_ratio.rs`](../../crates/shadcn-rune/src/components/aspect_ratio.rs).

![Aspect Ratio](../screenshots/scenes/blocks.png)

_Shown in the `blocks` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{AspectRatio};
```

## Usage

From the gallery (`examples/gallery/src/blocks.rs`):

```rust
AspectRatio::new(16.0 / 9.0).child(fill).build().radius(theme.radius_lg()).fill(theme.colors.muted)
```

## Notes

(Radix's `AspectRatio`: a box whose height follows its width).

## API

### `AspectRatio`

| Method | Description |
|---|---|
| `new(ratio: f32) -> AspectRatio` | Creates it with the given arguments. |
| `child(child: El) -> Self` | Adds one child element. |
| `build() -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
