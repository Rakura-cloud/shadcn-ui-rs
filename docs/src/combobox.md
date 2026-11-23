Autocomplete input and command palette with a list of suggestions.

## Usage

A combobox is a button that opens a popover with a searchable list. You own the value, the open flag, the search text and the highlighted row. It is pushed into the overlay `layer`.

```rust
use shadcn_ui_rs::components::Combobox;

Combobox::new("framework")
    .options([("next.js", "Next.js"), ("sveltekit", "SvelteKit"), ("nuxt.js", "Nuxt.js"), ("remix", "Remix"), ("astro", "Astro")])
    .value(state.pick.as_deref())
    .placeholder("Select framework...")
    .search_placeholder("Search framework...")
    .empty("No framework found.")
    .open(state.open)
    .query(&state.query)
    .active(Some(state.value.as_str()))
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .on_edit(|s: &mut State| &mut s.query)
    .on_active(|s: &mut State, value: &str| s.value = value.to_string())
    .on_select(|s: &mut State, value: &str| {
        s.pick = Some(value.to_string());
        s.open = false;
    })
    .build(theme, layer)
```
