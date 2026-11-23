A popup that displays information related to an element when it receives keyboard focus or the mouse hovers over it.

## Usage

Hover state is yours: set `open` in `on_open_change`.

```rust
use shadcn_ui_rs::components::{Button, Tooltip, Variant};

Tooltip::new("add")
    .open(state.open)
    .trigger(Button::new("Hover").variant(Variant::Outline).build(theme))
    .text("Add to library")
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```
