Extends the Dialog component to display content that complements the main content of the screen.

## Usage

Whether it is open is your state. It is pushed into the overlay `layer`.

```rust
use shadcn_rune::components::{Button, Sheet, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle};

Sheet::new("profile")
    .aria_label("Edit profile")
    .open(true)
    .side(SheetSide::Right)
    .on_close(|s: &mut State| s.open = false)
    .child(
        SheetHeader::new()
            .child(SheetTitle::new("Edit profile").build(theme))
            .child(SheetDescription::new("Make changes to your profile here.").build(theme))
            .build(theme),
    )
    .child(SheetFooter::new().child(Button::new("Save changes").build(theme)).build(theme))
    .build(theme, layer)
```

## Examples

### Sides

`SheetSide::Top`, `Right`, `Bottom` and `Left`.

```rust
use shadcn_rune::components::{Sheet, SheetHeader, SheetSide, SheetTitle};

Sheet::new("left")
    .aria_label("Navigation")
    .open(true)
    .side(SheetSide::Left)
    .child(SheetHeader::new().child(SheetTitle::new("Navigation").build(theme)).build(theme))
    .build(theme, layer)
```

### Without a close button

```rust
use shadcn_rune::components::Sheet;

Sheet::new("plain").aria_label("Plain sheet").open(true).show_close_button(false).build(theme, layer)
```
