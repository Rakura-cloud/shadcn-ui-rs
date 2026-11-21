# Select

Displays a list of options for the user to pick from, triggered by a button.

Rust port of the shadcn/ui Select. Source: [`select.rs`](../../crates/shadcn-rune/src/components/select.rs).

![Select](../screenshots/scenes/nativeselect.png)

_The `nativeselect` gallery scene, light theme._

## Usage

The chosen value and the open flag are your state. `on_change` takes two handlers: one for a picked value, one for open and close. It is pushed into the overlay `layer`.

```rust
use shadcn_rune::components::Select;

Select::new("fruit")
    .class("w-[180px]")
    .value(state.pick.as_deref())
    .placeholder("Select a fruit")
    .open(state.open)
    .label("Fruits")
    .item("apple", "Apple")
    .item("banana", "Banana")
    .item("blueberry", "Blueberry")
    .disabled_item("grapes", "Grapes")
    .separator()
    .label("Vegetables")
    .item("carrot", "Carrot")
    .item("potato", "Potato")
    .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

## Examples

### Scrollable

A list taller than 320 pt scrolls.

```rust
use shadcn_rune::components::Select;

Select::new("zones")
    .class("w-[240px]")
    .value(state.pick.as_deref())
    .placeholder("Select a time zone")
    .open(state.open)
    .item("Pacific/Honolulu", "Pacific/Honolulu")
    .item("America/Anchorage", "America/Anchorage")
    .item("America/Los_Angeles", "America/Los_Angeles")
    .item("America/Denver", "America/Denver")
    .item("America/Chicago", "America/Chicago")
    .item("America/New_York", "America/New_York")
    .item("America/Sao_Paulo", "America/Sao_Paulo")
    .item("Atlantic/Azores", "Atlantic/Azores")
    .item("Europe/London", "Europe/London")
    .item("Europe/Paris", "Europe/Paris")
    .item("Europe/Athens", "Europe/Athens")
    .item("Europe/Moscow", "Europe/Moscow")
    .item("Asia/Dubai", "Asia/Dubai")
    .item("Asia/Karachi", "Asia/Karachi")
    .item("Asia/Dhaka", "Asia/Dhaka")
    .item("Asia/Bangkok", "Asia/Bangkok")
    .item("Asia/Shanghai", "Asia/Shanghai")
    .item("Asia/Tokyo", "Asia/Tokyo")
    .item("Australia/Sydney", "Australia/Sydney")
    .item("Pacific/Auckland", "Pacific/Auckland")
    .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

### Small

```rust
use shadcn_rune::components::{Select, SelectSize};

Select::new("small")
    .size(SelectSize::Sm)
    .class("w-[140px]")
    .placeholder("Small")
    .value(state.pick.as_deref())
    .open(state.open)
    .item("a", "Apple")
    .item("b", "Banana")
    .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

### Disabled and invalid

```rust
use shadcn_rune::components::Select;

col()
    .gap(8.0)
    .child(Select::new("off").disabled(true).placeholder("Disabled").build(theme, layer))
    .child(Select::new("bad").invalid(true).placeholder("Invalid").build(theme, layer))
```

### Native

`native(true)` is shadcn's `NativeSelect`: a plain bordered box with a chevron.

```rust
use shadcn_rune::components::Select;

Select::new("status")
    .native(true)
    .class("w-[220px]")
    .value(state.pick.as_deref())
    .item("", "Select status")
    .item("todo", "Todo")
    .item("in-progress", "In Progress")
    .item("done", "Done")
    .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

## Differences from React

The value and `open` are the caller's state. The list is `item-aligned` like the TSX's default:
it opens over the trigger with the selected item (or the first) on the trigger's text. Arrow keys, Home/End and typeahead come from Rune's focus group. Gaps:
a list taller than `MAX_H` scrolls (from the top: it does not start at the selected item).

## API reference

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
| `on_change<S: 'static>(on_change: impl Fn(&mut S, &str) + 'static, on_open_change: impl Fn(&mut S, bool) + 'static) -> Self` | Called when the value changes. Receives the app state and the new value. |
| `build(theme: &Theme, layer: &mut Vec<El>) -> El` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |

### `SelectSize`

Variants: `Default`, `Sm`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |
