Extends the Dialog component to display content that complements the main content of the screen.

## Usage

Whether it is open is your state. It is pushed into the overlay `layer`.

```rust
use shadcn_ui_rs::components::{
    Button, Field, Input, Sheet, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle, Variant, field_label,
};

Sheet::new("profile")
    .aria_label("Edit profile")
    .open(state.open)
    .side(SheetSide::Right)
    .on_close(|s: &mut State| s.open = false)
    .child(
        SheetHeader::new()
            .child(SheetTitle::new("Edit profile").build(theme))
            .child(SheetDescription::new("Make changes to your profile here.").build(theme))
            .build(theme),
    )
    .child(
        col().w_full().px(16.0).child(
            Field::new()
                .child(field_label("Name").build(theme))
                .child(Input::new().aria_label("Name").placeholder("Pedro Duarte").value(&state.name).on_edit(|s: &mut State| &mut s.name).build(theme))
                .build(theme),
        ),
    )
    .child(
        SheetFooter::new()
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
    .child(Button::new("Open Sheet").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme))
    .child(text(name).color(theme.colors.muted_foreground))
```

## Examples

### Sides

`SheetSide::Top`, `Right`, `Bottom` and `Left`.

```rust
use shadcn_ui_rs::components::{Sheet, SheetHeader, SheetSide, SheetTitle, Button, Variant};

let sides = [("Top", SheetSide::Top), ("Right", SheetSide::Right), ("Bottom", SheetSide::Bottom), ("Left", SheetSide::Left)];
let (name, side) = sides[state.index];
Sheet::new(format!("sheet-{name}"))
    .aria_label(name)
    .open(state.open)
    .on_close(|s: &mut State| s.open = false)
    .side(side)
    .child(SheetHeader::new().child(SheetTitle::new(format!("From the {}", name.to_lowercase())).build(theme)).build(theme))
    .build(theme, layer);

row().gap(8.0).flex_wrap().justify_center().children(sides.into_iter().enumerate().map(|(i, (name, _))| {
    Button::new(name)
        .variant(Variant::Outline)
        .on_press(move |s: &mut State| {
            s.index = i;
            s.open = true;
        })
        .build(theme)
}))
```

### Without a close button

```rust
use shadcn_ui_rs::components::{Sheet, SheetFooter, SheetHeader, SheetTitle, Button, Variant};

Sheet::new("plain")
    .aria_label("Plain sheet")
    .open(state.open)
    .on_close(|s: &mut State| s.open = false)
    .show_close_button(false)
    .child(SheetHeader::new().child(SheetTitle::new("Press outside, or Escape").build(theme)).build(theme))
    .child(SheetFooter::new().child(Button::new("Or here").variant(Variant::Outline).on_press(|s: &mut State| s.open = false).build(theme)).build(theme))
    .build(theme, layer);

Button::new("Open Sheet").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```
