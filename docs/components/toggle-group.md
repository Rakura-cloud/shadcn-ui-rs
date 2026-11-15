# Toggle Group

Port of the shadcn/ui [Toggle Group](https://ui.shadcn.com/docs/components/toggle-group) component. Source: [`toggle_group.rs`](../../crates/shadcn-rune/src/components/toggle_group.rs).

![Toggle Group](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{ToggleGroup};
```

## Usage

From the gallery (`examples/gallery/src/controls.rs`):

```rust
ToggleGroup::new()
    .variant(ToggleVariant::Outline)
    .item(Toggle::icon_only(&BOLD).aria_label("Toggle bold").pressed(state.bold).on_toggle(|s: &mut App, v| s.controls.bold = v))
    .item(Toggle::icon_only(&ITALIC).aria_label("Toggle italic").pressed(state.italic).on_toggle(|s: &mut App, v| s.controls.italic = v))
    .item(Toggle::icon_only(&UNDERLINE).aria_label("Toggle underline").pressed(state.underline).on_toggle(|s: &mut App, v| s.controls.underline = v))
    .build(theme)
```

## Notes

The group gives every item its `variant` and `size` (the TSX's context) and, at `spacing` 0,
joins them: inner corners square, shadow off, and for `outline` the shared border drawn once
(an item overlaps its neighbour by the 1 pt border, as `border-l-0` leaves it). Which items are
on is the caller's state: pass each `Toggle` its `pressed`, and let `on_toggle` pick the
single or multiple rule.

## API

### `ToggleGroup`

| Method | Description |
|---|---|
| `new() -> ToggleGroup` | Creates it with shadcn's defaults. |
| `variant(variant: Variant) -> Self` | The `variant` prop. |
| `size(size: Size) -> Self` | The `size` prop. |
| `spacing(spacing: f32) -> Self` | Sets `spacing`. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `item(item: Toggle) -> Self` | Adds one item. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
