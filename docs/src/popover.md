Displays rich content in a portal, triggered by a button.

## Usage

Whether it is open is your state. It is pushed into the overlay `layer`.

```rust
use shadcn_rune::components::{Button, Popover, PopoverDescription, PopoverHeader, PopoverTitle, Variant};

Popover::new("dimensions")
    .aria_label("Dimensions")
    .open(true)
    .trigger(Button::new("Open popover").variant(Variant::Outline).build(theme))
    .child(
        PopoverHeader::new()
            .child(PopoverTitle::new("Dimensions").build(theme))
            .child(PopoverDescription::new("Set the dimensions for the layer.").build(theme))
            .build(theme),
    )
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

## Examples

### Offset

```rust
use shadcn_rune::components::{Button, Popover};

Popover::new("offset").aria_label("Offset").open(true).side_offset(12.0).trigger(Button::new("Open").build(theme)).child(text("Further away")).build(theme, layer)
```
