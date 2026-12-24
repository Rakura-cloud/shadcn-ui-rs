A window overlaid on the primary window, rendering the content underneath inert.

## Usage

Whether it is open is your state. It is pushed into the overlay `layer` and draws a dimmed backdrop. Escape and a press outside call `on_close`.

```rust
use shadcn_ui_rs::components::{
    Button, Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle, Field, Input, Variant, field_label,
};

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
        Field::new()
            .child(field_label("Name").build(theme))
            .child(Input::new().aria_label("Name").placeholder("Pedro Duarte").value(&state.name).on_edit(|s: &mut State| &mut s.name).build(theme))
            .build(theme),
    )
    .child(
        DialogFooter::new()
            .child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut State| s.open = false).build(theme))
            .child(
                Button::new("Save changes")
                    .on_press(|s: &mut State| {
                        s.value = s.name.text.to_string();
                        s.open = false;
                    })
                    .build(theme),
            )
            .build(theme),
    )
    .build(theme, layer);

let name = if state.value.is_empty() { "No name yet".to_string() } else { format!("Saved as {}", state.value) };
col()
    .items_center()
    .gap(12.0)
    .child(Button::new("Open Dialog").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme))
    .child(text(name).color(theme.colors.muted_foreground))
```

## Examples

### Without a close button

Escape and a press outside still close it.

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
use shadcn_ui_rs::components::{Dialog, DialogFooter, DialogHeader, DialogTitle, Button, Variant};

let choose = |label: &'static str| {
    Button::new(label).variant(Variant::Outline).on_press(move |s: &mut State| {
        s.value = label.to_string();
        s.open = false;
    })
};
Dialog::new("sticky")
    .aria_label("Pick a plan")
    .open(state.open)
    .on_close(|s: &mut State| s.open = false)
    .close_on_outside_press(false)
    .child(DialogHeader::new().child(DialogTitle::new("Pick a plan").build(theme)).build(theme))
    .child(DialogFooter::new().child(choose("Free").build(theme)).child(choose("Pro").build(theme)).build(theme))
    .build(theme, layer);

let plan = if state.value.is_empty() { "Pick a plan".to_string() } else { format!("Plan: {}", state.value) };
Button::new(plan).variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```
