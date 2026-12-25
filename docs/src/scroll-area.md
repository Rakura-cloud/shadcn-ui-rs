Augments native scroll functionality for custom, cross-browser styling.

## Usage

Give the area a fixed size with `class`, put taller content inside, and it scrolls with a thin overlay scrollbar.

```rust
use shadcn_ui_rs::components::{ScrollArea, Separator};

let mut list = col().padding(16.0).child(text("Tags"));
for n in (0..50).rev() {
    list = list.child(text(format!("v1.2.0-beta.{n}")).mt(8.0).mb(8.0)).child(Separator::new().build(theme));
}
ScrollArea::new().class("h-72 w-48 rounded-md border").child(list).build(theme)
```

## Examples

### Horizontal

```rust
use shadcn_ui_rs::components::ScrollArea;

let card = |n: usize| {
    row().w(120.0).h(80.0).items_center().justify_center().radius(theme.radius_md()).fill(theme.colors.muted).child(text(format!("Photo {n}")))
};
ScrollArea::new().horizontal(true).class("w-full max-w-96 rounded-md border").child(row().gap(16.0).padding(16.0).children((1..=8).map(card))).build(theme)
```
