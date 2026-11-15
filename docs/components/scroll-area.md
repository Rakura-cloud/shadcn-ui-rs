# Scroll Area

Port of the shadcn/ui [Scroll Area](https://ui.shadcn.com/docs/components/scroll-area) component. Source: [`scroll_area.rs`](../../crates/shadcn-rune/src/components/scroll_area.rs).

![Scroll Area](../screenshots/scenes/scrollarea.png)

_The `scrollarea` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{ScrollArea};
```

## Usage

From the gallery (`examples/gallery/src/extras.rs`):

```rust
ScrollArea::new().class("h-72 w-48 rounded-md border").child(tags).build(theme)
```

## Notes

The area is a clipped box (its classes) around a Rune scroll viewport whose scroll bar is drawn
in the TSX's look: a `bg-border` pill in a 10 pt gutter. Radix's default `type="hover"` is what
Rune's overlay bar does (it appears while scrolling or while the pointer is near the edge and
fades at rest). Gaps: vertical or horizontal, not both at once, and no `type="always"`.

## API

### `ScrollArea`

| Method | Description |
|---|---|
| `new() -> ScrollArea` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `horizontal(horizontal: bool) -> Self` | Sets `horizontal`. |
| `child(child: El) -> Self` | Adds one child element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
