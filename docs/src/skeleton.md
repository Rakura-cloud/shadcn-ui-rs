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
