Extends the Dialog component to display content that complements the main content of the screen.

## Usage

Whether it is open is your state. It is pushed into the overlay `layer`.

```rust
use shadcn_ui_rs::components::{Button, Sheet, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle, Variant};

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
    .child(SheetFooter::new().child(Button::new("Save changes").on_press(|s: &mut State| s.open = false).build(theme)).build(theme))
    .build(theme, layer);

Button::new("Open Sheet").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

## Examples

### Sides

`SheetSide::Top`, `Right`, `Bottom` and `Left`.

```rust
use shadcn_ui_rs::components::{Sheet, SheetHeader, SheetSide, SheetTitle, Button, Variant};

Sheet::new("left")
    .aria_label("Navigation")
    .open(state.open).on_close(|s: &mut State| s.open = false)
    .side(SheetSide::Left)
    .child(SheetHeader::new().child(SheetTitle::new("Navigation").build(theme)).build(theme))
    .build(theme, layer);

Button::new("Open Sheet").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

### Without a close button

```rust
use shadcn_ui_rs::components::{Sheet, Button, Variant};

Sheet::new("plain").aria_label("Plain sheet").open(state.open).on_close(|s: &mut State| s.open = false).show_close_button(false).build(theme, layer);

Button::new("Open Sheet").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```
