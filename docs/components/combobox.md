# Combobox

Port of the shadcn/ui [Combobox](https://ui.shadcn.com/docs/components/combobox) component. Source: [`combobox.rs`](../../crates/shadcn-rune/src/components/combobox.rs).

![Combobox](../screenshots/scenes/combobox.png)

_The `combobox` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{Combobox};
```

## Usage

From the gallery (`examples/gallery/src/pickers.rs`):

```rust
Combobox::new("combobox")
    .options(FRAMEWORKS)
    .value(state.combo_value.as_deref())
    .placeholder("Select framework...")
    .search_placeholder("Search framework...")
    .empty("No framework found.")
    .open(state.combo_open)
    .query(&state.combo_query)
    .active(state.combo_active.as_deref())
    .on_open_change(|s: &mut App, open| {
        s.pickers.combo_open = open;
        // The popover unmounts its Command, so the search starts over.
        s.pickers.combo_query = TextEdit::new("");
        s.pickers.combo_active = None;
    })
    .on_edit(|s: &mut App| &mut s.pickers.combo_query)
    .on_active(|s: &mut App, value| s.pickers.combo_active = Some(value.to_string()))
    .on_search(|s: &mut App| s.pickers.combo_active = None)
    // The demo clears the value when the chosen option is pressed again.
    .on_select(|s: &mut App, value| {
        let p = &mut s.pickers;
        p.combo_value = if p.combo_value.as_deref() == Some(value) { None } else { Some(value.to_string()) };
        p.combo_open = false;
        p.combo_query = TextEdit::new("");
        p.combo_active = None;
    })
    .build(theme, layer)
```

## Notes

outline `Button` that holds a `Command` list, with a trailing check on the chosen option.

The value, `open`, the query and the active option are the caller's state.
`Combobox::on_select` gets the pressed option's value (the demo clears the value when it is
pressed again: that is the caller's `if`) and `Combobox::on_open_change` the trigger's toggle,
Escape and an outside press. The `@base-ui` `combobox.tsx` in the registry (multiple values,
chips, a clear button) is not ported.

## API

### `Combobox`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> Combobox` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `options<V: Into<String>, L: Into<String>>(options: impl IntoIterator<Item = (V, L)>) -> Self` | Sets `options`. |
| `value(value: Option<&str>) -> Self` | The current value. The caller owns this state. |
| `placeholder(placeholder: impl Into<String>) -> Self` | Placeholder text shown while empty. |
| `search_placeholder(placeholder: impl Into<String>) -> Self` | Sets `search_placeholder`. |
| `empty(empty: impl Into<String>) -> Self` | Sets `empty`. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `query(query: &TextEdit) -> Self` | The current search query. |
| `active(active: Option<&str>) -> Self` | Which item is active. The caller owns this state. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `on_open_change<S: 'static>(f: impl Fn(&mut S, bool) + 'static) -> Self` | Called when it opens or closes (trigger press, Escape, outside press). |
| `on_edit<S: 'static>(f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static) -> Self` | Called as the text is edited. |
| `on_search<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Called when the search text changes. |
| `on_active<S: 'static>(f: impl Fn(&mut S, &str) + 'static) -> Self` | Called when the active item changes (hover or arrow keys). |
| `on_select<S: 'static>(f: impl Fn(&mut S, &str) + 'static) -> Self` | Called when an entry is picked. |
| `build(theme: &Theme, layer: &mut Vec<El>) -> El` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |
