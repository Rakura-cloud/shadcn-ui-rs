Displays content within a desired ratio.

## Usage

`AspectRatio::new(ratio)` takes width divided by height. It fills the width it is given and sets its own height.

```rust
use shadcn_ui_rs::components::AspectRatio;

AspectRatio::new(16.0 / 9.0)
    .child(text("16:9"))
    .build()
    .radius(theme.radius_lg())
    .fill(theme.colors.muted)
```

## Examples

### Square

```rust
use shadcn_ui_rs::components::AspectRatio;

AspectRatio::new(1.0).child(text("1:1")).build().fill(theme.colors.muted)
```

### Changing the ratio

```rust
use shadcn_ui_rs::components::{AspectRatio, Toggle, ToggleGroup, ToggleVariant};

let ratios = [("1:1", 1.0), ("4:3", 4.0 / 3.0), ("16:9", 16.0 / 9.0)];
let (name, ratio) = ratios[state.index];
let mut group = ToggleGroup::new().variant(ToggleVariant::Outline);
for (i, (label, _)) in ratios.into_iter().enumerate() {
    group = group.item(Toggle::new(label).pressed(state.index == i).on_toggle(move |s: &mut State, _| s.index = i));
}
col()
    .w(280.0)
    .items_center()
    .gap(16.0)
    .child(group.build(theme))
    .child(AspectRatio::new(ratio).child(text(name)).build().radius(theme.radius_lg()).fill(theme.colors.muted))
```
