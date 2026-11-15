# Hover Card

Port of the shadcn/ui [Hover Card](https://ui.shadcn.com/docs/components/hover-card) component. Source: [`hover_card.rs`](../../crates/shadcn-rune/src/components/hover_card.rs).

![Hover Card](../screenshots/scenes/hovercard.png)

_The `hovercard` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{HoverCard};
```

## Usage

From the gallery (`examples/gallery/src/menus.rs`):

```rust
HoverCard::new("hover")
    .open(state.hover)
    .trigger(Button::new("@nextjs").variant(Variant::Link).build(theme))
    .child(body)
    .on_open_change(|s: &mut App, open| s.menus.hover = open)
    .build(theme, layer)
```

## Notes

`open` is the caller's state and `HoverCard::on_open_change` reports the pointer entering or
leaving the trigger or the card. The trigger opens it after Radix's 700 ms; closing is at once
rather than after 300 ms, since the trigger and the card are two hover areas and a delayed close
from one would race the other's enter. The card's area includes the gap to the trigger, so
crossing it does not close the card.

## API

### `HoverCard`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> HoverCard` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `side(side: Side) -> Self` | Which side of the trigger or window it appears on. |
| `align(align: Align) -> Self` | Alignment against the trigger (`start`, `center`, `end`). |
| `side_offset(side_offset: f32) -> Self` | Gap between the trigger and the popup, in points. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `trigger(trigger: El) -> Self` | The element that opens it. |
| `child(child: El) -> Self` | Adds one child element. |
| `on_open_change<S: 'static>(f: impl Fn(&mut S, bool) + 'static) -> Self` | Called when it opens or closes (trigger press, Escape, outside press). |
| `build(theme: &Theme, layer: &mut Vec<El>) -> El` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |
