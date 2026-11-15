# Select

Port of the shadcn/ui [Select](https://ui.shadcn.com/docs/components/select) component. Source: [`select.rs`](../../crates/shadcn-rune/src/components/select.rs).

![Select](../screenshots/scenes/nativeselect.png)

_The `nativeselect` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{Select, SelectSize};
```

## Usage

From the gallery (`examples/gallery/src/extras.rs`):

```rust
Select::new("ns-status")
    .native(true)
    .class("w-[220px]")
    .value(Some(&state.native_value[0]))
    .open(state.native_open[0])
    .item("", "Select status")
    .item("todo", "Todo")
    .item("done", "Done")
    .on_change(|s: &mut App, v| s.extras.native_value[0] = v.to_string(), |s: &mut App, open| s.extras.native_open[0] = open)
    .build(theme, layer)
```

## Notes

The value and `open` are the caller's state. The list is `item-aligned` like the TSX's default:
it opens over the trigger with the selected item (or the first) on the trigger's text. Arrow keys, Home/End and typeahead come from Rune's focus group. Gaps:
a list taller than the window is not scrolled.

## API

### `Select`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> Select` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `value(value: Option<&str>) -> Self` | The current value. The caller owns this state. |
| `placeholder(placeholder: impl Into<String>) -> Self` | Placeholder text shown while empty. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `size(size: SelectSize) -> Self` | The `size` prop. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `invalid(invalid: bool) -> Self` | Marks it `aria-invalid`: destructive border and ring. |
| `native(native: bool) -> Self` | Sets `native`. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `content_class(class: impl AsRef<str>) -> Self` | Extra classes for the content. |
| `label(label: impl Into<String>) -> Self` | The text label. |
| `item(value: impl Into<String>, label: impl Into<String>) -> Self` | Adds one item. |
| `disabled_item(value: impl Into<String>, label: impl Into<String>) -> Self` | Sets `disabled_item`. |
| `separator() -> Self` | Adds a separator. |
| `on_change<S: 'static>( self, on_change: impl Fn(&mut S, &str) + 'static, on_open_change: impl Fn(&mut S, bool) + 'static, ) -> Self` | Called when the value changes. Receives the app state and the new value. |
| `build(theme: &Theme, layer: &mut Vec<El>) -> El` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |

### `SelectSize`

Variants: `Default`, `Sm`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |
