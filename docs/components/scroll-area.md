# Scroll Area

Augments native scroll functionality for custom, cross-browser styling.

Rust port of the shadcn/ui Scroll Area. Source: [`scroll_area.rs`](../../crates/shadcn-rune/src/components/scroll_area.rs).

![Scroll Area](../screenshots/scenes/scrollarea.png)

_The `scrollarea` gallery scene, light theme._

## Usage

Give the area a fixed size with `class`, put taller content inside, and it scrolls with a thin overlay scrollbar.

```rust
use shadcn_rune::components::ScrollArea;

ScrollArea::new()
    .class("h-72 w-48 rounded-md border")
    .child(col().gap(8.0).padding(16.0).child(text("v1.2.0-beta.50")).child(text("v1.2.0-beta.49")).child(text("v1.2.0-beta.48")))
    .build(theme)
```

## Examples

### Horizontal

```rust
use shadcn_rune::components::ScrollArea;

ScrollArea::new().horizontal(true).class("w-96 rounded-md border").child(row().gap(16.0).padding(16.0).child(text("One")).child(text("Two"))).build(theme)
```

## Differences from React

The area is a clipped box (its classes) around a Rune scroll viewport whose scroll bar is drawn
in the TSX's look: a `bg-border` pill in a 10 pt gutter. Radix's default `type="hover"` is what
Rune's overlay bar does (it appears while scrolling or while the pointer is near the edge and
fades at rest). Gaps: vertical or horizontal, not both at once, and no `type="always"`.

## API reference

### `ScrollArea`

| Method | Description |
|---|---|
| `new() -> ScrollArea` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `horizontal(horizontal: bool) -> Self` | Sets `horizontal`. |
| `child(child: El) -> Self` | Adds one child element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
