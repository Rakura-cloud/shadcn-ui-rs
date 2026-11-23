Renders an accessible label associated with controls.

## Usage

```rust
use shadcn_ui_rs::components::Label;

Label::new("Your email address").build(theme)
```

## Examples

### Press to toggle a control

`on_press` lets a label forward a press to its control, as clicking a `<label>` does.

```rust
use shadcn_ui_rs::components::{Checkbox, Label};

row()
    .gap(8.0)
    .items_center()
    .child(Checkbox::new().aria_label("Accept terms").checked(state.on).on_toggle(|s: &mut State, c: bool| s.on = c).build(theme))
    .child(Label::new("Accept terms").on_press(|s: &mut State| s.on = !s.on).build(theme))
```

### Disabled

```rust
use shadcn_ui_rs::components::Label;

Label::new("Disabled").disabled(true).build(theme)
```
