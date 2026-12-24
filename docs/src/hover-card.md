For sighted users to preview content available behind a link.

## Usage

Hover state is yours: set `open` in `on_open_change`. Put the card's content in `child`. A touch screen has no hover: there it opens only if your trigger opens it, as this one does.

```rust
use rune::TextStyle;
use shadcn_ui_rs::components::{Avatar, AvatarFallback, Button, HoverCard, Variant};

HoverCard::new("nextjs")
    .open(state.open)
    .trigger(Button::new("@nextjs").variant(Variant::Link).on_press(|s: &mut State| s.open = !s.open).build(theme))
    .child(
        row()
            .w_full()
            .justify_between()
            .items_start()
            .gap(16.0)
            .child(Avatar::new().child(AvatarFallback::new("VC").build(theme)).build(theme))
            .child(
                col()
                    .grow(1.0)
                    .gap(4.0)
                    .child(text("@nextjs").font(TextStyle::new(14.0, 600.0).lh(20.0)).color(theme.colors.foreground))
                    .child(text("The React Framework – created and maintained by @vercel.").wrap().w_full().font(TextStyle::new(14.0, 400.0).lh(20.0)).color(theme.colors.foreground))
                    .child(text("Joined December 2021").font(TextStyle::new(12.0, 400.0).lh(16.0)).color(theme.colors.muted_foreground)),
            ),
    )
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```
