# Radio Group

Port of the shadcn/ui [Radio Group](https://ui.shadcn.com/docs/components/radio-group) component. Source: [`radio_group.rs`](../../crates/shadcn-rune/src/components/radio_group.rs).

![Radio Group](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{RadioGroup, RadioGroupItem};
```

## Usage

From the gallery (`examples/gallery/src/controls.rs`):

```rust
RadioGroupItem::new().checked(state.radio == value).on_select(move |s: &mut App| s.controls.radio = value).build(theme)
```

## Notes

The group is its `grid gap-3` box; the selected value lives in the caller's state, and each
`RadioGroupItem` is told whether it is the selected one and what selecting it does, as
`super::Checkbox` is told its state. The indicator is Lucide's `CircleIcon` at `size-2`.

## API

### `RadioGroup`

`grid gap-3`; its items take arrow keys (Rune's focus group selects as it moves).

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `style(&self, theme: &Theme) -> Style` | Applies a `Style` directly. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `RadioGroupItem`

| Method | Description |
|---|---|
| `new() -> RadioGroupItem` | Creates it with shadcn's defaults. |
| `checked(checked: bool) -> Self` | Whether it is checked. The caller owns this state. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `invalid(invalid: bool) -> Self` | Marks it `aria-invalid`: destructive border and ring. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `on_select<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Called when an entry is picked. |
| `on_select_tx<S: 'static>(f: impl Fn(&mut S, &mut Tx) + 'static) -> Self` | Handler for `select tx`. Receives the app state. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
