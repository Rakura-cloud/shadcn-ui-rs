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
use shadcn_ui_rs::components::{Button, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle};

col()
    .items_center()
    .gap(24.0)
    .child(EmptyHeader::new().child(EmptyTitle::new("No results").build(theme)).child(EmptyDescription::new("Try a different search.").build(theme)).build(theme))
    .child(EmptyContent::new().child(Button::new("Clear filters").build(theme)).build(theme))
```
