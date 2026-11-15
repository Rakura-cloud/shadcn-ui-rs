# Resizable

Port of the shadcn/ui [Resizable](https://ui.shadcn.com/docs/components/resizable) component. Source: [`resizable.rs`](../../crates/shadcn-rune/src/components/resizable.rs).

![Resizable](../screenshots/scenes/resizable.png)

_The `resizable` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{ResizablePanelGroup};
```

## Usage

From the gallery (`examples/gallery/src/extras.rs`):

```rust
ResizablePanelGroup::new()
    .vertical(true)
    .sizes(&state.inner)
    .length(199.0)
    .class("h-[200px]")
    .panel(25.0, centered("Two"))
    .handle(true)
    .panel(75.0, centered("Three"))
    .on_resize(|s: &mut App, sizes| s.extras.inner = sizes)
    .build(theme)
```

## Notes

(react-resizable-panels).

The panel sizes (percentages that add up to 100) are the caller's state: pass them with
`ResizablePanelGroup::sizes` and take dragged ones from `ResizablePanelGroup::on_resize`.
Rune has no container queries, so the group needs its length along its axis
(`ResizablePanelGroup::length`, in points) to turn a drag distance into a percentage.
Gaps: no keyboard resizing, no min/max or collapsible panels (a panel stops at 5%), no
layout persistence.

## API

### `ResizablePanelGroup`

| Method | Description |
|---|---|
| `new() -> ResizablePanelGroup` | Creates it with shadcn's defaults. |
| `vertical(vertical: bool) -> Self` | Lays it out vertically. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `panel(default_size: f32, content: El) -> Self` | Sets `panel`. |
| `handle(grip: bool) -> Self` | Sets `handle`. |
| `sizes(sizes: &[f32]) -> Self` | Sets `sizes`. |
| `length(length: f32) -> Self` | How many slots or characters. |
| `on_resize<S: 'static>(f: impl Fn(&mut S, Vec<f32>) + 'static) -> Self` | Handler for `resize`. Receives the app state. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
