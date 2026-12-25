An indicator that can be used to show a loading state.

## Usage

```rust
use shadcn_ui_rs::components::Spinner;

Spinner::new().build(theme)
```

## Examples

### Size and color

```rust
use shadcn_ui_rs::components::Spinner;

Spinner::new().class("size-8 text-primary").build(theme)
```

### In a button

The button is disabled while it works. A timer in `AppSpec::poll` sets `open` back to false.

```rust
use shadcn_ui_rs::components::{Button, Spinner, Variant};

let button = Button::new(if state.open { "Loading" } else { "Load more" }).variant(Variant::Outline).disabled(state.open).on_press_tx(|s: &mut State, tx| {
    s.open = true;
    s.due = (tx.clock() + 2.0) as f32;
    tx.wake_at(tx.clock() + 2.0);
});
if state.open { button.child(Spinner::new().build(theme)) } else { button }.build(theme)
```
