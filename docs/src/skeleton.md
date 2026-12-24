Use to show a placeholder while content is loading.

## Usage

```rust
use shadcn_ui_rs::components::Skeleton;

row()
    .gap(16.0)
    .items_center()
    .child(Skeleton::new().class("size-12 rounded-full").build(theme))
    .child(
        col()
            .gap(8.0)
            .child(Skeleton::new().class("h-4 w-[250px]").build(theme))
            .child(Skeleton::new().class("h-4 w-[200px]").build(theme)),
    )
```

## Examples

### While something loads

```rust
use shadcn_ui_rs::components::{Avatar, AvatarFallback, Button, Skeleton, Variant};

let line = |loaded: &str, class: &str| if state.on { text(loaded.to_string()) } else { Skeleton::new().class(class).build(theme) };
let face = if state.on {
    Avatar::new().class("size-12").child(AvatarFallback::new("CN").class("size-12").build(theme)).build(theme)
} else {
    Skeleton::new().class("size-12 rounded-full").build(theme)
};
col()
    .items_center()
    .gap(24.0)
    .child(
        row()
            .gap(16.0)
            .items_center()
            .child(face)
            .child(col().w(250.0).h(44.0).justify_center().gap(8.0).child(line("Chris Nolan", "h-4 w-[250px]")).child(line("chris@example.com", "h-4 w-[200px]"))),
    )
    .child(Button::new(if state.on { "Load again" } else { "Finish loading" }).variant(Variant::Outline).on_press(|s: &mut State| s.on = !s.on).build(theme))
```
