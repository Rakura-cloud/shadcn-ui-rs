A modal dialog that interrupts the user with important content and expects a response.

## Usage

An alert dialog is pushed into the app's overlay `layer`, which is drawn above the page. Whether it is open is your state.

```rust
use shadcn_ui_rs::components::{AlertDialog, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, Button, Variant};

AlertDialog::new("delete-account")
    .aria_label("Are you absolutely sure?")
    .open(state.open)
    .on_close(|s: &mut State| s.open = false)
    .child(
        AlertDialogHeader::new()
            .child(AlertDialogTitle::new("Are you absolutely sure?").build(theme))
            .child(AlertDialogDescription::new("This action cannot be undone.").build(theme))
            .build(theme),
    )
    .child(
        AlertDialogFooter::new()
            .child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut State| s.open = false).build(theme))
            .child(
                Button::new("Continue")
                    .on_press(|s: &mut State| {
                        s.on = true;
                        s.open = false;
                    })
                    .build(theme),
            )
            .build(theme),
    )
    .build(theme, layer);

col()
    .items_center()
    .gap(12.0)
    .child(Button::new("Show Dialog").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme))
    .child(text(if state.on { "Account deleted." } else { "Your account is active." }).color(theme.colors.muted_foreground))
```

## Examples

### Small

The `sm` size is narrower and stacks the footer buttons in a grid.

```rust
use shadcn_ui_rs::components::{AlertDialog, AlertDialogSize, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, Button, Variant};

AlertDialog::new("small")
    .aria_label("Allow accessory to connect?")
    .open(state.open)
    .on_close(|s: &mut State| s.open = false)
    .size(AlertDialogSize::Sm)
    .child(AlertDialogHeader::new().size(AlertDialogSize::Sm).child(AlertDialogTitle::new("Allow accessory to connect?").build(theme)).build(theme))
    .child(
        AlertDialogFooter::new()
            .size(AlertDialogSize::Sm)
            .child(Button::new("Don't allow").variant(Variant::Outline).on_press(|s: &mut State| s.open = false).build(theme))
            .child(Button::new("Allow").on_press(|s: &mut State| s.open = false).build(theme))
            .build(theme),
    )
    .build(theme, layer);

Button::new("Show Dialog").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```
