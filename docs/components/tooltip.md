# Tooltip

A popup that displays information related to an element when it receives keyboard focus or the mouse hovers over it.

Rust port of the shadcn/ui Tooltip. Source: [`tooltip.rs`](../../crates/shadcn-rune/src/components/tooltip.rs).

![Tooltip](../screenshots/scenes/popups.png)

_Shown in the `popups` gallery scene (full page, click to open)._

## Usage

Hover state is yours: set `open` in `on_open_change`.

```rust
use shadcn_rune::components::{Button, Tooltip, Variant};

Tooltip::new("add")
    .open(state.open)
    .trigger(Button::new("Hover").variant(Variant::Outline).build(theme))
    .text("Add to library")
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

## Differences from React

Whether it shows is the caller's state: pass `open` and report hover through
`Tooltip::on_open_change`, which also reports Escape (`false`) while the trigger has focus.
Gap: Rune has no focus-change event, so focusing the trigger does not open it. The surface goes in the app's overlay layer; `build` returns the
trigger to place in the page. The arrow is a 10 pt square turned 45°, as the TSX draws it.

## API reference

### `Tooltip`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> Tooltip` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `side(side: Side) -> Self` | Which side of the trigger or window it appears on. |
| `align(align: Align) -> Self` | Alignment against the trigger (`start`, `center`, `end`). |
| `side_offset(side_offset: f32) -> Self` | Gap between the trigger and the popup, in points. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `trigger(trigger: El) -> Self` | The element that opens it. |
| `text(label: impl Into<String>) -> Self` | Sets `text`. |
| `child(child: El) -> Self` | Adds one child element. |
| `on_open_change<S: 'static>(f: impl Fn(&mut S, bool) + 'static) -> Self` | Called when it opens or closes (trigger press, Escape, outside press). |
| `build(theme: &Theme, layer: &mut Vec<El>) -> El` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |
