A carousel with motion and swipe built on a scrolling track.

## Usage

The current slide index is your state. Give the carousel its `length` in points along the scroll axis.

```rust
use shadcn_rune::components::Carousel;

Carousel::new()
    .class("w-full max-w-xs")
    .length(320.0)
    .index(0)
    .item(text("1"))
    .item(text("2"))
    .item(text("3"))
    .on_change(|s: &mut State, i: usize| s.index = i)
    .build(theme)
```

## Examples

### Vertical

```rust
use shadcn_rune::components::Carousel;

Carousel::new().vertical(true).length(200.0).item(text("1")).item(text("2")).build(theme)
```
