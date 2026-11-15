An interactive component which expands and collapses a panel.

## Usage

`Collapsible::new(open)` takes the open state. The first `child` is always visible (it is the header, with your trigger in it). Each `content` shows only while open.

```rust
use shadcn_rune::components::{Button, Collapsible, Variant};

Collapsible::new(true)
    .class("flex w-[350px] flex-col gap-2")
    .child(
        row()
            .items_center()
            .justify_between()
            .child(text("@peduarte starred 3 repositories"))
            .child(Button::new("Toggle").variant(Variant::Ghost).on_press(|s: &mut State| s.open = !s.open).build(theme)),
    )
    .child(text("@radix-ui/primitives"))
    .content(text("@radix-ui/colors"))
    .content(text("@stitches/react"))
    .build(theme)
```
