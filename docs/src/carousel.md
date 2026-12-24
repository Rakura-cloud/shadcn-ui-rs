A carousel with motion and swipe built on a scrolling track.

## Usage

The current slide index is your state. Give the carousel its `length` in points along the scroll axis. The arrows move one slide; so does a swipe or a drag.

```rust
use rune::TextStyle;
use shadcn_ui_rs::components::{Card, CardContent, Carousel};

let slide = |n: u32| {
    Card::new().class("w-full").child(
        CardContent::new()
            .class("flex h-40 items-center justify-center p-6")
            .child(text(n.to_string()).font(TextStyle::new(36.0, 600.0).lh(40.0)).color(theme.colors.foreground))
            .build(theme),
    ).build(theme)
};
Carousel::new()
    .class("w-[200px]")
    .length(200.0)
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
use shadcn_ui_rs::components::{Card, CardContent, Carousel};

let slide = |n: u32| {
    Card::new().class("w-full").child(
        CardContent::new()
            .class("flex h-32 items-center justify-center p-6")
            .child(text(n.to_string()).font(TextStyle::new(30.0, 600.0).lh(36.0)).color(theme.colors.foreground))
            .build(theme),
    ).build(theme)
};
Carousel::new()
    .class("w-[200px]")
    .length(200.0)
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
use shadcn_ui_rs::components::{Card, CardContent, Carousel};

let slide = |n: u32| {
    Card::new().class("w-full").child(
        CardContent::new()
            .class("flex h-32 items-center justify-center p-6")
            .child(text(n.to_string()).font(TextStyle::new(36.0, 600.0).lh(40.0)).color(theme.colors.foreground))
            .build(theme),
    ).build(theme)
};
Carousel::new()
    .class("w-[200px]")
    .vertical(true)
    .length(180.0)
    .index(state.index)
    .item(slide(1))
    .item(slide(2))
    .item(slide(3))
    .on_change(|s: &mut State, i: usize| s.index = i)
    .build(theme)
    // Room for the arrows.
    .my(48.0)
```
