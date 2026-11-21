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

### Sizes

`basis-1/2` on every item: `per_view(2)`. `wrap(true)` is `opts.loop`. Autoplay is your timer: call `carousel_next_slide(index, count, per_view)` from it.

```rust
use rune::TextStyle;
use shadcn_rune::components::{Card, CardContent, Carousel};

let slide = |n: u32| {
    Card::new().class("w-full").child(
        CardContent::new()
            .class("flex h-32 items-center justify-center p-6")
            .child(text(n.to_string()).font(TextStyle::new(30.0, 600.0).lh(36.0)).color(theme.colors.foreground))
            .build(theme),
    ).build(theme)
};
Carousel::new()
    .class("w-full max-w-sm")
    .length(384.0)
    .per_view(2)
    .wrap(true)
    .index(state.index)
    .item(slide(1))
    .item(slide(2))
    .item(slide(3))
    .item(slide(4))
    .item(slide(5))
    .on_change(|s: &mut State, i: usize| s.index = i)
    .build(theme)
```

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
for the previous / next buttons, the arrow keys and a swipe). Each slide fills the viewport (or `1/n` of it, see `Carousel::per_view`) and
the track slides on Rune's offset spring. Rune has no container queries, so the slide length
along the axis (`Carousel::length`, 320 for `max-w-xs`) is passed in. `opts={{ loop: true }}` is
`Carousel::wrap`: past the last slide the track runs back to the first (Embla keeps cloned
slides, so it keeps moving forward). `Carousel::per_view` is `basis-1/n`: several slides show at once and the last
position leaves the final slides in view. Autoplay is the caller's timer (`AppSpec::poll`), which calls
`next_slide` and its own handler. Gap: no finger-following drag.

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
| `per_view(n: usize) -> Self` | Sets `per_view`. |
| `item(item: El) -> Self` | Adds one item. |
| `on_change<S: 'static>(f: impl Fn(&mut S, usize) + 'static) -> Self` | Called when the value changes. Receives the app state and the new value. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### Functions

| Function | Description |
|---|---|
| `next_slide(index: usize, count: usize, per_view: usize) -> usize` | Embla Autoplay's step for a timer the caller runs: the next position, back to the first after the last. |
