A versatile component for displaying content with media, title, description, and actions.

## Usage

```rust
use shadcn_ui_rs::{components::{Button, Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemMediaVariant, ItemTitle, ItemVariant, Size, Variant}, icons};

let (icon, about, action) = if state.on {
    (&icons::CIRCLE_CHECK, "You confirmed that it was you.", "Undo")
} else {
    (&icons::INFO, "New login detected from unknown device.", "It was me")
};
Item::new()
    .class("w-full max-w-md")
    .variant(ItemVariant::Outline)
    .child(ItemMedia::new().variant(ItemMediaVariant::Icon).icon(icon).build(theme))
    .child(
        ItemContent::new()
            .child(ItemTitle::new("Security Alert").build(theme))
            .child(ItemDescription::new(about).build(theme))
            .build(theme),
    )
    .child(ItemActions::new().child(Button::new(action).variant(Variant::Outline).size(Size::Sm).on_press(|s: &mut State| s.on = !s.on).build(theme)).build(theme))
    .build(theme)
```

## Examples

### Variants

```rust
use shadcn_ui_rs::components::{Item, ItemContent, ItemTitle, ItemVariant};

col()
    .w_full()
    .gap(8.0)
    .child(Item::new().child(ItemContent::new().child(ItemTitle::new("Default").build(theme)).build(theme)).build(theme))
    .child(Item::new().variant(ItemVariant::Outline).child(ItemContent::new().child(ItemTitle::new("Outline").build(theme)).build(theme)).build(theme))
    .child(Item::new().variant(ItemVariant::Muted).child(ItemContent::new().child(ItemTitle::new("Muted").build(theme)).build(theme)).build(theme))
```

### Link

An item with `on_press` is the link item: it takes focus, shows a pointer and fills with `bg-accent/50` on hover over 100 ms.

```rust
use shadcn_ui_rs::components::{Item, ItemContent, ItemDescription, ItemTitle, ItemVariant};

Item::new()
    .variant(ItemVariant::Outline)
    .on_press(|s: &mut State| s.count += 1)
    .child(
        ItemContent::new()
            .child(ItemTitle::new("Open the settings").build(theme))
            .child(ItemDescription::new(format!("Opened {} times", state.count)).build(theme))
            .build(theme),
    )
    .build(theme)
```

### Small

```rust
use shadcn_ui_rs::components::{Item, ItemContent, ItemSize, ItemTitle};

Item::new().size(ItemSize::Sm).child(ItemContent::new().child(ItemTitle::new("Compact item").build(theme)).build(theme)).build(theme)
```

### Group with separators

```rust
use shadcn_ui_rs::components::{Item, ItemContent, ItemGroup, ItemTitle, item_separator};

ItemGroup::new()
    .child(Item::new().child(ItemContent::new().child(ItemTitle::new("One").build(theme)).build(theme)).build(theme))
    .child(item_separator(theme))
    .child(Item::new().child(ItemContent::new().child(ItemTitle::new("Two").build(theme)).build(theme)).build(theme))
    .build(theme)
```
