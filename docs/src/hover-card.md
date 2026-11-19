For sighted users to preview content available behind a link.

## Usage

Hover state is yours: set `open` in `on_open_change`. Put the card's content in `child`.

```rust
use shadcn_rune::components::{Button, HoverCard, Variant};

HoverCard::new("nextjs")
    .open(state.open)
    .trigger(Button::new("@nextjs").variant(Variant::Link).build(theme))
    .child(text("The React Framework – created and maintained by @vercel."))
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```
