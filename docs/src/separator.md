Visually or semantically separates content.

## Usage

```rust
use shadcn_ui_rs::components::Separator;

Separator::new().build(theme)
```

## Examples

### Vertical

Vertical separators need a height from their parent.

```rust
use shadcn_ui_rs::components::{Separator, SeparatorOrientation};

row()
    .h(20.0)
    .gap(16.0)
    .items_center()
    .child(text("Blog"))
    .child(Separator::new().orientation(SeparatorOrientation::Vertical).build(theme))
    .child(text("Docs"))
```
