A vertically stacked set of interactive headings that each reveal a section of content.

## Usage

The list of open items is your state. Pass it to `open`, and update it in `on_toggle`.

```rust
use shadcn_ui_rs::components::{Accordion, AccordionItem};

Accordion::new()
    .class("w-full")
    .open(state.list.clone())
    .item(AccordionItem::new("item-1", "Is it accessible?").child(text("Yes. It adheres to the WAI-ARIA design pattern.")))
    .item(AccordionItem::new("item-2", "Is it styled?").child(text("Yes. It comes with default styles that match the other components' aesthetic.")))
    .item(AccordionItem::new("item-3", "Is it animated?").child(text("Yes. It's animated by default, but you can disable it if you prefer.")))
    .on_toggle(|s: &mut State, value: &str, open: bool, _| {
        // One item at a time, like `type="single" collapsible`.
        s.list = if open { vec![value.to_string()] } else { Vec::new() };
    })
    .build(theme)
```

## Examples

### Several items open at once

`open` takes any list of item values, so more than one section can be open.

```rust
use shadcn_ui_rs::components::{Accordion, AccordionItem};

Accordion::new()
    .class("w-full")
    .open(state.list.clone())
    .item(AccordionItem::new("a", "First").child(text("One")))
    .item(AccordionItem::new("b", "Second").child(text("Two")))
    .on_toggle(|s: &mut State, value: &str, open: bool, _| {
        if open { s.list.push(value.to_string()) } else { s.list.retain(|v| v != value) }
    })
    .build(theme)
```

### Disabled item

```rust
use shadcn_ui_rs::components::{Accordion, AccordionItem};

Accordion::new()
    .class("w-full")
    .open(state.list.clone())
    .item(AccordionItem::new("a", "Open this one").child(text("The next one stays shut.")))
    .item(AccordionItem::new("b", "Can't open this").disabled(true))
    .on_toggle(|s: &mut State, value: &str, open: bool, _| {
        s.list = if open { vec![value.to_string()] } else { Vec::new() };
    })
    .build(theme)
```
