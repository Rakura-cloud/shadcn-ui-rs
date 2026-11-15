Autocomplete input and command palette with a list of suggestions.

## Usage

A combobox is a button that opens a popover with a searchable list. You own the value, the open flag, the search text and the highlighted row. It is pushed into the overlay `layer`.

```rust
use rune::TextEdit;
use shadcn_rune::components::Combobox;

Combobox::new("framework")
    .options([("next", "Next.js"), ("svelte", "SvelteKit"), ("nuxt", "Nuxt.js")])
    .value(Some("next"))
    .placeholder("Select framework...")
    .search_placeholder("Search framework...")
    .empty("No framework found.")
    .open(true)
    .query(&TextEdit::new(""))
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .on_edit(|s: &mut State| &mut s.query)
    .on_active(|s: &mut State, value: &str| s.pick = Some(value.to_string()))
    .on_select(|s: &mut State, value: &str| s.pick = Some(value.to_string()))
    .build(theme, layer)
```
