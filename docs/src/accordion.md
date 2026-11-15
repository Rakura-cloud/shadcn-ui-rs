A vertically stacked set of interactive headings that each reveal a section of content.

## Usage

The list of open items is your state. Pass it to `open`, and update it in `on_toggle`.

```rust
use shadcn_rune::components::{Accordion, AccordionItem};

Accordion::new()
    .class("w-full")
    .open(["item-1"])
    .item(AccordionItem::new("item-1", "Is it accessible?").child(text("Yes. It adheres to the WAI-ARIA design pattern.")))
    .item(AccordionItem::new("item-2", "Is it styled?").child(text("Yes. It comes with default styles.")))
    .on_toggle(|s: &mut State, value: &str, open: bool, _| {
        if open { s.tab = value.to_string() } else if s.tab == value { s.tab.clear() }
    })
    .build(theme)
```

## Examples

### Several items open at once

`open` takes any list of item values, so more than one section can be open.

```rust
use shadcn_rune::components::{Accordion, AccordionItem};

Accordion::new()
    .class("w-full")
    .open(["a", "b"])
    .item(AccordionItem::new("a", "First").child(text("One")))
    .item(AccordionItem::new("b", "Second").child(text("Two")))
    .build(theme)
```

### Disabled item

```rust
use shadcn_rune::components::{Accordion, AccordionItem};

Accordion::new()
    .class("w-full")
    .item(AccordionItem::new("a", "Can't open this").disabled(true))
    .build(theme)
```
