Use the Empty component to display an empty state.

## Usage

```rust
use shadcn_ui_rs::{components::{EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle}, icons};

EmptyHeader::new()
    .child(EmptyMedia::new().variant(EmptyMediaVariant::Icon).icon(&icons::SEARCH).build(theme))
    .child(EmptyTitle::new("No projects yet").build(theme))
    .child(EmptyDescription::new("You haven't created any projects yet. Get started by creating your first project.").build(theme))
    .build(theme)
```

## Examples

### With actions

`EmptyContent` holds buttons under the header.

```rust
use shadcn_ui_rs::components::{Button, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle, Variant};

let (title, about, action) = if state.on {
    ("12 results", "Every project, without a filter.", "Filter by archived")
} else {
    ("No results", "None of your projects is archived.", "Clear filters")
};
let button = Button::new(action).variant(if state.on { Variant::Outline } else { Variant::Default });
col()
    .items_center()
    .gap(24.0)
    .child(EmptyHeader::new().child(EmptyTitle::new(title).build(theme)).child(EmptyDescription::new(about).build(theme)).build(theme))
    .child(EmptyContent::new().child(button.on_press(|s: &mut State| s.on = !s.on).build(theme)).build(theme))
```
