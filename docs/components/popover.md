# Popover

Port of the shadcn/ui [Popover](https://ui.shadcn.com/docs/components/popover) component. Source: [`popover.rs`](../../crates/shadcn-rune/src/components/popover.rs).

![Popover](../screenshots/scenes/popups.png)

_Shown in the `popups` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Popover, PopoverDescription, PopoverHeader, PopoverTitle};
```

## Usage

From the gallery (`examples/gallery/src/popups.rs`):

```rust
Popover::new("pop")
    .open(state.pop)
    .trigger(Button::new("Open popover").variant(Variant::Outline).build(theme))
    .child(body)
    .on_open_change(|s: &mut App, open| s.popups.pop = open)
    .build(theme, layer)
```

## Notes

`open` is the caller's state; `Popover::on_open_change` reports the trigger's press, Escape and
a press outside. The surface is a modal: focus moves into it and goes back to the trigger on
close, and a press outside closes it but is swallowed, where Radix lets it through to the control
it landed on. `build` returns the trigger for the page and pushes the surface into `layer`.

## API

### `Popover`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> Popover` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `side(side: Side) -> Self` | Which side of the trigger or window it appears on. |
| `align(align: Align) -> Self` | Alignment against the trigger (`start`, `center`, `end`). |
| `side_offset(side_offset: f32) -> Self` | Gap between the trigger and the popup, in points. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `trigger(trigger: El) -> Self` | The element that opens it. |
| `child(child: El) -> Self` | Adds one child element. |
| `on_open_change<S: 'static>(f: impl Fn(&mut S, bool) + 'static) -> Self` | Called when it opens or closes (trigger press, Escape, outside press). |
| `build(theme: &Theme, layer: &mut Vec<El>) -> El` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |
