A panel that slides in from the edge of the screen.

## Usage

Whether it is open is your state. It is pushed into the overlay `layer`. `side` picks the edge; the title and description take the same `side`.

```rust
use shadcn_rune::components::{Button, Drawer, DrawerDescription, DrawerFooter, DrawerHeader, DrawerSide, DrawerTitle, Variant};

Drawer::new("goal")
    .aria_label("Move Goal")
    .open(true)
    .side(DrawerSide::Bottom)
    .on_close(|s: &mut State| s.open = false)
    .child(
        DrawerHeader::new()
            .child(DrawerTitle::new("Move Goal").side(DrawerSide::Bottom).build(theme))
            .child(DrawerDescription::new("Set your daily activity goal.").side(DrawerSide::Bottom).build(theme))
            .build(theme),
    )
    .child(
        DrawerFooter::new()
            .child(Button::new("Submit").on_press(|s: &mut State| s.open = false).build(theme))
            .child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut State| s.open = false).build(theme))
            .build(theme),
    )
    .build(theme, layer)
```

## Examples

### Right side

```rust
use shadcn_rune::components::{Drawer, DrawerHeader, DrawerSide, DrawerTitle};

Drawer::new("right")
    .aria_label("Settings")
    .open(true)
    .side(DrawerSide::Right)
    .child(DrawerHeader::new().child(DrawerTitle::new("Settings").side(DrawerSide::Right).build(theme)).build(theme))
    .build(theme, layer)
```
