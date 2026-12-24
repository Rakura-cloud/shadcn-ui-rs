A control that allows the user to toggle between checked and not checked.

## Usage

The checked state is yours. `on_toggle` reports the state a press flipped to.

```rust
use shadcn_ui_rs::components::Checkbox;

Checkbox::new().aria_label("Accept terms").checked(state.on).on_toggle(|s: &mut State, checked: bool| s.on = checked).build(theme)
```

## Examples

### Indeterminate

For a box that stands for several, while only some of them are checked.

```rust
use shadcn_ui_rs::components::{Checkbox, Label};

let names = ["Recents", "Home", "Applications"];
let picked = state.list.len();
let line = |indent: f32, checkbox: Checkbox, label: Label| row().gap(8.0).ml(indent).items_center().child(checkbox.build(theme)).child(label.build(theme));
let toggle = |s: &mut State, name: &str| {
    if s.list.iter().any(|n| n == name) { s.list.retain(|n| n != name) } else { s.list.push(name.to_string()) }
};
let all = move |s: &mut State| s.list = if s.list.len() == names.len() { Vec::new() } else { names.map(String::from).to_vec() };
col()
    .gap(12.0)
    .child(line(
        0.0,
        Checkbox::new().aria_label("Everything").checked(picked == names.len()).indeterminate(picked > 0 && picked < names.len()).on_toggle(move |s: &mut State, _| all(s)),
        Label::new("Everything").on_press(all),
    ))
    .children(names.map(|name| {
        line(
            24.0,
            Checkbox::new().aria_label(name).checked(state.list.iter().any(|n| n == name)).on_toggle(move |s: &mut State, _| toggle(s, name)),
            Label::new(name).on_press(move |s: &mut State| toggle(s, name)),
        )
    }))
```

### Disabled

```rust
use shadcn_ui_rs::components::Checkbox;

Checkbox::new().aria_label("Accept terms").disabled(true).build(theme)
```

### Invalid

```rust
use shadcn_ui_rs::components::{Checkbox, Label};

// Invalid until it is checked.
row()
    .gap(8.0)
    .items_center()
    .child(Checkbox::new().aria_label("I agree").invalid(!state.on).checked(state.on).on_toggle(|s: &mut State, c: bool| s.on = c).build(theme))
    .child(Label::new("I agree").on_press(|s: &mut State| s.on = !s.on).build(theme))
```

### With a label

```rust
use shadcn_ui_rs::components::{Checkbox, Label};

row()
    .gap(8.0)
    .items_center()
    .child(Checkbox::new().aria_label("Accept terms and conditions").checked(state.on).on_toggle(|s: &mut State, c: bool| s.on = c).build(theme))
    .child(Label::new("Accept terms and conditions").on_press(|s: &mut State| s.on = !s.on).build(theme))
```
