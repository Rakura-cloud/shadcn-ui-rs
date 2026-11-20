# Hover Card

For sighted users to preview content available behind a link.

Rust port of the shadcn/ui Hover Card. Source: [`hover_card.rs`](../../crates/shadcn-rune/src/components/hover_card.rs).

![Hover Card](../screenshots/scenes/hovercard.png)

_The `hovercard` gallery scene, light theme._

## Usage

Hover state is yours: set `open` in `on_open_change`. Put the card's content in `child`.

```rust
use rune::TextStyle;
use shadcn_rune::components::{Avatar, AvatarFallback, Button, HoverCard, Variant};

HoverCard::new("nextjs")
    .open(state.open)
    .trigger(Button::new("@nextjs").variant(Variant::Link).build(theme))
    .child(
        row()
            .w_full()
            .justify_between()
            .items_start()
            .gap(16.0)
            .child(Avatar::new().child(AvatarFallback::new("VC").build(theme)).build(theme))
            .child(
                col()
                    .grow(1.0)
                    .gap(4.0)
                    .child(text("@nextjs").font(TextStyle::new(14.0, 600.0).lh(20.0)).color(theme.colors.foreground))
                    .child(text("The React Framework – created and maintained by @vercel.").wrap().w_full().font(TextStyle::new(14.0, 400.0).lh(20.0)).color(theme.colors.foreground))
                    .child(text("Joined December 2021").font(TextStyle::new(12.0, 400.0).lh(16.0)).color(theme.colors.muted_foreground)),
            ),
    )
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

## Differences from React

`open` is the caller's state and `HoverCard::on_open_change` reports the pointer entering or
leaving the trigger or the card. The trigger opens it after Radix's 700 ms; closing is at once
rather than after 300 ms, since the trigger and the card are two hover areas and a delayed close
from one would race the other's enter. The card's area includes the gap to the trigger, so
crossing it does not close the card.

## API reference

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
