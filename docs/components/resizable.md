# Resizable

Accessible resizable panel groups and layouts with keyboard support.

Rust port of the shadcn/ui Resizable. Source: [`resizable.rs`](../../crates/shadcn-rune/src/components/resizable.rs).

![Resizable](../screenshots/scenes/resizable.png)

_The `resizable` gallery scene, light theme._

## Usage

Panel sizes (percentages) are your state; `on_resize` reports the new ones while a handle is dragged, and a focused handle moves with the arrow keys. Give the group its `length` in points along its axis. Groups nest: here a vertical group is the second panel of a horizontal one.

```rust
use rune::TextStyle;
use shadcn_rune::components::ResizablePanelGroup;

let pane = |label: &str, height: f32| {
    row()
        .w_full()
        .h(height)
        .items_center()
        .justify_center()
        .padding(24.0)
        .child(text(label.to_string()).font(TextStyle::new(14.0, 600.0).lh(20.0)).color(theme.colors.foreground))
};
ResizablePanelGroup::new()
    .sizes(&state.sizes)
    .length(446.0)
    .class("max-w-md rounded-lg border")
    .panel(50.0, pane("One", 200.0))
    .handle(false)
    .panel(
        50.0,
        ResizablePanelGroup::new()
            .vertical(true)
            .sizes(&state.sizes2)
            .length(200.0)
            .panel(25.0, pane("Two", 50.0))
            .handle(false)
            .panel(75.0, pane("Three", 150.0))
            .on_resize(|s: &mut State, sizes: Vec<f32>| s.sizes2 = sizes)
            .build(theme),
    )
    .on_resize(|s: &mut State, sizes: Vec<f32>| s.sizes = sizes)
    .build(theme)
```

## Examples

### Vertical

```rust
use rune::TextStyle;
use shadcn_rune::components::ResizablePanelGroup;

let pane = |label: &str| {
    row()
        .w_full()
        .h_full()
        .items_center()
        .justify_center()
        .padding(24.0)
        .child(text(label.to_string()).font(TextStyle::new(14.0, 600.0).lh(20.0)).color(theme.colors.foreground))
};
ResizablePanelGroup::new()
    .vertical(true)
    .sizes(&state.sizes)
    .length(200.0)
    .class("h-[200px] max-w-md rounded-lg border")
    .panel(25.0, pane("Header"))
    .handle(false)
    .panel(75.0, pane("Content"))
    .on_resize(|s: &mut State, sizes: Vec<f32>| s.sizes = sizes)
    .build(theme)
```

### Handle

`handle(true)` draws the grip, as `withHandle` does.

```rust
use rune::TextStyle;
use shadcn_rune::components::ResizablePanelGroup;

let pane = |label: &str| {
    row()
        .w_full()
        .h(200.0)
        .items_center()
        .justify_center()
        .child(text(label.to_string()).font(TextStyle::new(14.0, 600.0).lh(20.0)).color(theme.colors.foreground))
};
ResizablePanelGroup::new()
    .sizes(&state.sizes)
    .length(446.0)
    .class("max-w-md rounded-lg border")
    .panel(25.0, pane("Sidebar"))
    .handle(true)
    .panel(75.0, pane("Content"))
    .on_resize(|s: &mut State, sizes: Vec<f32>| s.sizes = sizes)
    .build(theme)
```

### Limits

`limits(min, max)` is `minSize` and `maxSize` for the panel added last, in percent: this one stays between 30 and 70.

```rust
use rune::TextStyle;
use shadcn_rune::components::ResizablePanelGroup;

let pane = |label: &str| {
    row().w_full().h(120.0).items_center().justify_center().child(text(label.to_string()).font(TextStyle::new(14.0, 600.0).lh(20.0)).color(theme.colors.foreground))
};
ResizablePanelGroup::new()
    .sizes(&state.sizes)
    .length(446.0)
    .class("max-w-md rounded-lg border")
    .panel(50.0, pane("30 to 70"))
    .limits(30.0, 70.0)
    .handle(true)
    .panel(50.0, pane("The rest"))
    .on_resize(|s: &mut State, sizes: Vec<f32>| s.sizes = sizes)
    .build(theme)
```

## Differences from React

The panel sizes (percentages that add up to 100) are the caller's state: pass them with
`ResizablePanelGroup::sizes` and take dragged ones from `ResizablePanelGroup::on_resize`.
Rune has no container queries, so the group needs its length along its axis
(`ResizablePanelGroup::length`, in points) to turn a drag distance into a percentage.
A focused handle moves with the arrow keys (10 % a press, as react-resizable-panels does) and
`ResizablePanelGroup::limits` sets a panel's `minSize` and `maxSize`. Gaps: no collapsible
panels, no layout persistence.

## API reference

### `ResizablePanelGroup`

| Method | Description |
|---|---|
| `new() -> ResizablePanelGroup` | Creates it with shadcn's defaults. |
| `vertical(vertical: bool) -> Self` | Lays it out vertically. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `panel(default_size: f32, content: El) -> Self` | Sets `panel`. |
| `limits(min: f32, max: f32) -> Self` | Sets `limits`. |
| `handle(grip: bool) -> Self` | Sets `handle`. |
| `sizes(sizes: &[f32]) -> Self` | Sets `sizes`. |
| `length(length: f32) -> Self` | How many slots or characters. |
| `on_resize<S: 'static>(f: impl Fn(&mut S, Vec<f32>) + 'static) -> Self` | Handler for `resize`. Receives the app state. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
