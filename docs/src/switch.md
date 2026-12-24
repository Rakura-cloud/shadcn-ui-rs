A control that allows the user to toggle between checked and not checked.

## Usage

The checked state is yours. `on_toggle` reports the state a press flipped to.

```rust
use shadcn_ui_rs::components::Switch;

Switch::new().aria_label("Airplane Mode").checked(state.on).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme)
```

## Examples

### Small

```rust
use shadcn_ui_rs::components::{Switch, SwitchSize};

Switch::new().aria_label("Airplane Mode").size(SwitchSize::Sm).checked(state.on).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme)
```

### Disabled

```rust
use shadcn_ui_rs::components::Switch;

Switch::new().aria_label("Airplane Mode").checked(true).disabled(true).build(theme)
```

### With a label

```rust
use shadcn_ui_rs::components::{Label, Switch};

row()
    .gap(8.0)
    .items_center()
    .child(Switch::new().aria_label("Airplane Mode").checked(state.on).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme))
    .child(Label::new("Airplane Mode").on_press(|s: &mut State| s.on = !s.on).build(theme))
```
