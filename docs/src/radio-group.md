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
        .child(Label::new(label.to_string()).build(theme))
};
RadioGroup::new().child(item(0, "Default")).child(item(1, "Comfortable")).child(item(2, "Compact")).build(theme)
```

## Examples

### Disabled and invalid

```rust
use shadcn_ui_rs::components::RadioGroupItem;

row().gap(12.0).child(RadioGroupItem::new().aria_label("Option").disabled(true).build(theme)).child(RadioGroupItem::new().aria_label("Option").invalid(true).build(theme))
```
