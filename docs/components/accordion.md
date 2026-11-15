# Accordion

Port of the shadcn/ui [Accordion](https://ui.shadcn.com/docs/components/accordion) component. Source: [`accordion.rs`](../../crates/shadcn-rune/src/components/accordion.rs).

![Accordion](../screenshots/scenes/layout.png)

_Shown in the `layout` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Accordion, AccordionItem};
```

## Usage

From the gallery (`examples/gallery/src/layout.rs`):

```rust
Accordion::new()
    .class("w-full")
    .open(state.open.iter().cloned())
    .item(item("item-1", "Is it accessible?", "Yes. It adheres to the WAI-ARIA design pattern."))
    .item(item("item-2", "Is it styled?", "Yes. It comes with default styles that match the other components."))
    .item(item("item-3", "Is it animated?", "Yes. It is animated by default."))
    .on_toggle(|s: &mut App, value, open, _| {
        s.layout.open.retain(|v| v != value);
        if open {
            s.layout.open.push(value.to_string());
        }
    })
    .build(theme)
```

## Notes

Which items are open is the caller's state (pass the open values; `on_toggle` reports the value
pressed and whether it should now be open, so "single" or "multiple" is the caller's rule).
Gaps against the TSX: the trigger doesn't underline on hover, and content appears without the
200 ms height animation.

## API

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
