# Carousel

A carousel with motion and swipe built on a scrolling track.

Rust port of the shadcn/ui Carousel. Source: [`carousel.rs`](../../crates/shadcn-rune/src/components/carousel.rs).

![Carousel](../screenshots/scenes/carousel.png)

_The `carousel` gallery scene, light theme._

## Usage

The current slide index is your state. Give the carousel its `length` in points along the scroll axis. The arrows move one slide; so does a swipe or a drag.

```rust
use rune::TextStyle;
use shadcn_rune::components::{Card, CardContent, Carousel};

let slide = |n: u32| {
    Card::new().class("w-full").child(
        CardContent::new()
            .class("flex h-64 items-center justify-center p-6")
            .child(text(n.to_string()).font(TextStyle::new(36.0, 600.0).lh(40.0)).color(theme.colors.foreground))
            .build(theme),
    ).build(theme)
};
Carousel::new()
    .class("w-full max-w-xs")
    .length(320.0)
    .index(state.index)
    .item(slide(1))
    .item(slide(2))
    .item(slide(3))
    .item(slide(4))
    .item(slide(5))
    .on_change(|s: &mut State, i: usize| s.index = i)
    .build(theme)
```

## Examples

### Vertical

```rust
use rune::TextStyle;
use shadcn_rune::components::{Card, CardContent, Carousel};

let slide = |n: u32| {
    Card::new().class("w-full").child(
        CardContent::new()
            .class("flex h-32 items-center justify-center p-6")
            .child(text(n.to_string()).font(TextStyle::new(36.0, 600.0).lh(40.0)).color(theme.colors.foreground))
            .build(theme),
    ).build(theme)
};
Carousel::new()
    .class("w-full max-w-xs")
    .vertical(true)
    .length(160.0)
    .index(state.index)
    .item(slide(1))
    .item(slide(2))
    .item(slide(3))
    .on_change(|s: &mut State, i: usize| s.index = i)
    .build(theme)
```

## Differences from React

The shown slide is the caller's state (`Carousel::index`, reported by `Carousel::on_change`
for the previous / next buttons, the arrow keys and a swipe). Each slide fills the viewport and
the track slides on Rune's offset spring. Rune has no container queries, so the slide length
along the axis (`Carousel::length`, 320 for `max-w-xs`) is passed in. `opts={{ loop: true }}` is
`Carousel::wrap`: past the last slide the track runs back to the first (Embla keeps cloned
slides, so it keeps moving forward). Gaps: slides are always full width (no `basis-1/2`), no
finger-following drag, no autoplay.

## API reference

### `Carousel`

| Method | Description |
|---|---|
| `new() -> Carousel` | Creates it with shadcn's defaults. |
| `vertical(vertical: bool) -> Self` | Lays it out vertically. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `length(length: f32) -> Self` | How many slots or characters. |
| `index(index: usize) -> Self` | Sets `index`. |
| `wrap(wrap: bool) -> Self` | Sets `wrap`. |
| `item(item: El) -> Self` | Adds one item. |
| `on_change<S: 'static>(f: impl Fn(&mut S, usize) + 'static) -> Self` | Called when the value changes. Receives the app state and the new value. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
