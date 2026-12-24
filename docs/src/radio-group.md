A set of checkable buttons where no more than one can be checked at a time.

## Usage

Which item is checked is your state. Give each item `checked` and an `on_select` that stores its value.

```rust
use shadcn_ui_rs::components::{Label, RadioGroup, RadioGroupItem};

let item = |value: usize, label: &str| {
    row()
        .gap(12.0)
        .items_center()
        .child(RadioGroupItem::new().aria_label(label.to_string()).checked(state.index == value).on_select(move |s: &mut State| s.index = value).build(theme))
        .child(Label::new(label.to_string()).on_press(move |s: &mut State| s.index = value).build(theme))
};
RadioGroup::new().child(item(0, "Default")).child(item(1, "Comfortable")).child(item(2, "Compact")).build(theme)
```

## Examples

### Disabled and invalid

The second is invalid until it is picked.

```rust
use shadcn_ui_rs::components::{Label, RadioGroup, RadioGroupItem};

let line = |item: RadioGroupItem, label: Label| row().gap(12.0).items_center().child(item.build(theme)).child(label.build(theme));
RadioGroup::new()
    .child(line(RadioGroupItem::new().aria_label("Disabled").disabled(true), Label::new("Disabled").disabled(true)))
    .child(line(
        RadioGroupItem::new().aria_label("Required").invalid(!state.on).checked(state.on).on_select(|s: &mut State| s.on = true),
        Label::new("Required").on_press(|s: &mut State| s.on = true),
    ))
    .build(theme)
```
