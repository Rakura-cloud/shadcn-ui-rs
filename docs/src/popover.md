Displays rich content in a portal, triggered by a button.

## Usage

Whether it is open is your state. It is pushed into the overlay `layer`.

```rust
use shadcn_ui_rs::components::{Button, Input, Label, Popover, PopoverDescription, PopoverHeader, PopoverTitle, Variant};

Popover::new("dimensions")
    .aria_label("Dimensions")
    .open(state.open)
    .trigger(Button::new("Open popover").variant(Variant::Outline).build(theme))
    .child(
        col()
            .w_full()
            .child(
                PopoverHeader::new()
                    .child(PopoverTitle::new("Dimensions").build(theme))
                    .child(PopoverDescription::new("Set the dimensions for the layer.").build(theme))
                    .build(theme),
            )
            .child(
                row()
                    .w_full()
                    .mt(12.0)
                    .items_center()
                    .gap(16.0)
                    .child(Label::new("Width").build(theme))
                    .child(Input::new().aria_label("Width").value(&state.name).class("h-8 min-w-0 flex-1").on_edit(|s: &mut State| &mut s.name).build(theme)),
            ),
    )
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

## Examples

### Offset

```rust
use shadcn_ui_rs::components::{Button, Popover};

Popover::new("offset")
    .aria_label("Offset")
    .open(state.open)
    .side_offset(12.0)
    .trigger(Button::new("Open").build(theme))
    .child(text("Further away"))
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```
