A control that allows the user to toggle between checked and not checked.

## Usage

The checked state is yours. `on_toggle` reports the state a press flipped to.

```rust
use shadcn_ui_rs::components::Checkbox;

Checkbox::new().aria_label("Accept terms").checked(state.on).on_toggle(|s: &mut State, checked: bool| s.on = checked).build(theme)
```

## Examples

### Indeterminate

```rust
use shadcn_ui_rs::components::Checkbox;

Checkbox::new().aria_label("Accept terms").indeterminate(true).build(theme)
```

### Disabled

```rust
use shadcn_ui_rs::components::Checkbox;

Checkbox::new().aria_label("Accept terms").disabled(true).build(theme)
```

### Invalid

```rust
use shadcn_ui_rs::components::Checkbox;

Checkbox::new().aria_label("Accept terms").invalid(true).build(theme)
```

### With a label

```rust
use shadcn_ui_rs::components::{Checkbox, Label};

row()
    .gap(8.0)
    .items_center()
    .child(Checkbox::new().aria_label("Accept terms and conditions").checked(state.on).on_toggle(|s: &mut State, c: bool| s.on = c).build(theme))
    .child(Label::new("Accept terms and conditions").build(theme))
```
