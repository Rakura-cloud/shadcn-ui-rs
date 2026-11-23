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
