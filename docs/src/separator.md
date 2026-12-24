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
use shadcn_ui_rs::components::{Button, Separator, SeparatorOrientation, Size, Variant};

let link = |i: usize, label: &str| {
    let class = if state.index == i { "" } else { "font-normal text-muted-foreground" };
    Button::new(label).variant(Variant::Ghost).size(Size::Sm).class(class).on_press(move |s: &mut State| s.index = i).build(theme)
};
let line = || Separator::new().orientation(SeparatorOrientation::Vertical).build(theme);
col()
    .gap(12.0)
    .child(row().h(32.0).gap(8.0).items_center().child(link(0, "Blog")).child(line()).child(link(1, "Docs")).child(line()).child(link(2, "Source")))
    .child(Separator::new().build(theme))
    .child(text(["Twelve posts", "Fifty-four components", "On GitHub"][state.index]).color(theme.colors.muted_foreground))
```
