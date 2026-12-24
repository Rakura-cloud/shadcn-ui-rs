An interactive component which expands and collapses a panel.

## Usage

`Collapsible::new(open)` takes the open state. The first `child` is always visible (it is the header, with your trigger in it). Each `content` shows only while open.

```rust
use shadcn_ui_rs::components::{Button, Collapsible, Size, Variant};
use shadcn_ui_rs::icons;

let item = |label: &str| row().w_full().px(16.0).py(8.0).border(1.0, theme.colors.border).border_layout().radius(theme.radius_md()).child(text(label.to_string()));
Collapsible::new(state.open)
    .class("flex w-full max-w-[350px] flex-col gap-2")
    .child(
        row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(16.0)
            .px(16.0)
            .child(text("@peduarte starred 3 repositories"))
            .child(
                Button::icon_only(&icons::CHEVRONS_UP_DOWN)
                    .aria_label("Toggle")
                    .variant(Variant::Ghost)
                    .size(Size::Icon)
                    .class("size-8")
                    .on_press(|s: &mut State| s.open = !s.open)
                    .build(theme),
            ),
    )
    .child(item("@radix-ui/primitives"))
    .content(item("@radix-ui/colors"))
    .content(item("@stitches/react"))
    .build(theme)
```
