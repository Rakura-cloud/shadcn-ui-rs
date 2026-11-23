Augments native scroll functionality for custom, cross-browser styling.

## Usage

Give the area a fixed size with `class`, put taller content inside, and it scrolls with a thin overlay scrollbar.

```rust
use shadcn_ui_rs::components::ScrollArea;

ScrollArea::new()
    .class("h-72 w-48 rounded-md border")
    .child(col().gap(8.0).padding(16.0).child(text("v1.2.0-beta.50")).child(text("v1.2.0-beta.49")).child(text("v1.2.0-beta.48")))
    .build(theme)
```

## Examples

### Horizontal

```rust
use shadcn_ui_rs::components::ScrollArea;

ScrollArea::new().horizontal(true).class("w-96 rounded-md border").child(row().gap(16.0).padding(16.0).child(text("One")).child(text("Two"))).build(theme)
```
