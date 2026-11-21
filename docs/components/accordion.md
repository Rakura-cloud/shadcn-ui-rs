# Accordion

A vertically stacked set of interactive headings that each reveal a section of content.

Rust port of the shadcn/ui Accordion. Source: [`accordion.rs`](../../crates/shadcn-rune/src/components/accordion.rs).

![Accordion](../screenshots/scenes/layout.png)

_Shown in the `layout` gallery scene (full page, click to open)._

## Usage

The list of open items is your state. Pass it to `open`, and update it in `on_toggle`.

```rust
use shadcn_rune::components::{Accordion, AccordionItem};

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
use shadcn_rune::components::{Accordion, AccordionItem};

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
use shadcn_rune::components::{Accordion, AccordionItem};

Accordion::new()
    .class("w-full")
    .item(AccordionItem::new("a", "Can't open this").disabled(true))
    .build(theme)
```

## Differences from React

Which items are open is the caller's state (pass the open values; `on_toggle` reports the value
pressed and whether it should now be open, so "single" or "multiple" is the caller's rule).
Gaps against the TSX: the trigger doesn't underline on hover, and the chevron cross-fades to its
up twin where the web turns it (a turned layer blanks the CPU painter).

## API reference

### `Accordion`

| Method | Description |
|---|---|
| `new() -> Accordion` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `open<I, V>(values: I) -> Self where` | Whether it is open. The caller owns this state. |
| `item(item: AccordionItem) -> Self` | Adds one item. |
| `on_toggle<S: 'static>(f: impl Fn(&mut S, &str, bool, &mut Tx) + 'static) -> Self` | Called when toggled, with the app state and the new state. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `AccordionItem`

| Method | Description |
|---|---|
| `new(value: impl Into<String>, title: impl Into<String>) -> AccordionItem` | Creates it with the given arguments. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `trigger_class(class: impl AsRef<str>) -> Self` | Extra classes for the trigger. |
| `content_class(class: impl AsRef<str>) -> Self` | Extra classes for the content. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `child(child: El) -> Self` | Adds one child element. |
