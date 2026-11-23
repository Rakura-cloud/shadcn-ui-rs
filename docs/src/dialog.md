A window overlaid on the primary window, rendering the content underneath inert.

## Usage

Whether it is open is your state. It is pushed into the overlay `layer` and draws a dimmed backdrop. Escape and a press outside call `on_close`.

```rust
use shadcn_ui_rs::components::{Button, Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle, Variant};

Dialog::new("profile")
    .aria_label("Edit profile")
    .open(state.open)
    .on_close(|s: &mut State| s.open = false)
    .child(
        DialogHeader::new()
            .child(DialogTitle::new("Edit profile").build(theme))
            .child(DialogDescription::new("Make changes to your profile here. Click save when you're done.").build(theme))
            .build(theme),
    )
    .child(
        DialogFooter::new()
            .child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut State| s.open = false).build(theme))
            .child(Button::new("Save changes").on_press(|s: &mut State| s.open = false).build(theme))
            .build(theme),
    )
    .build(theme, layer);

Button::new("Open Dialog").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

## Examples

### Without a close button

```rust
use shadcn_ui_rs::components::{Dialog, DialogHeader, DialogTitle, Button, Variant};

Dialog::new("plain")
    .aria_label("Plain dialog")
    .open(state.open).on_close(|s: &mut State| s.open = false)
    .show_close_button(false)
    .child(DialogHeader::new().child(DialogTitle::new("No close button").build(theme)).build(theme))
    .build(theme, layer);

Button::new("Open Dialog").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

### Only the buttons close it

```rust
use shadcn_ui_rs::components::{Dialog, DialogHeader, DialogTitle, Button, Variant};

Dialog::new("sticky")
    .aria_label("Pick an option")
    .open(state.open).on_close(|s: &mut State| s.open = false)
    .close_on_outside_press(false)
    .child(DialogHeader::new().child(DialogTitle::new("Pick an option").build(theme)).build(theme))
    .build(theme, layer);

Button::new("Open Dialog").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```
