# Carousel

Port of the shadcn/ui [Carousel](https://ui.shadcn.com/docs/components/carousel) component. Source: [`carousel.rs`](../../crates/shadcn-rune/src/components/carousel.rs).

![Carousel](../screenshots/scenes/carousel.png)

_The `carousel` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{Carousel};
```

## Usage

From the gallery (`examples/gallery/src/extras.rs`):

```rust
Carousel::new().class("w-full max-w-xs").length(320.0).index(state.slide).on_change(|s: &mut App, i| s.extras.slide = i)
```

## Notes

The shown slide is the caller's state (`Carousel::index`, reported by `Carousel::on_change`
for the previous / next buttons, the arrow keys and a swipe). Each slide fills the viewport and
the track slides on Rune's offset spring. Rune has no container queries, so the slide length
along the axis (`Carousel::length`, 320 for `max-w-xs`) is passed in. Gaps: slides are always
full width (no `basis-1/2`), no finger-following drag, no looping, no autoplay.

## API

### `Carousel`

| Method | Description |
|---|---|
| `new() -> Carousel` | Creates it with shadcn's defaults. |
| `vertical(vertical: bool) -> Self` | Lays it out vertically. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `length(length: f32) -> Self` | How many slots or characters. |
| `index(index: usize) -> Self` | Sets `index`. |
| `item(item: El) -> Self` | Adds one item. |
| `on_change<S: 'static>(f: impl Fn(&mut S, usize) + 'static) -> Self` | Called when the value changes. Receives the app state and the new value. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
