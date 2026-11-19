# Popover

Displays rich content in a portal, triggered by a button.

Rust port of the shadcn/ui Popover. Source: [`popover.rs`](../../crates/shadcn-rune/src/components/popover.rs).

![Popover](../screenshots/scenes/popups.png)

_Shown in the `popups` gallery scene (full page, click to open)._

## Usage

Whether it is open is your state. It is pushed into the overlay `layer`.

```rust
use shadcn_rune::components::{Button, Input, Label, Popover, PopoverDescription, PopoverHeader, PopoverTitle, Variant};

Popover::new("dimensions")
    .aria_label("Dimensions")
    .open(state.open)
    .trigger(Button::new("Open popover").variant(Variant::Outline).build(theme))
    .child(
        col()
            .w_full()
            .child(
                PopoverHeader::new()
                    .child(PopoverTitle::new("Dimensions").build(theme))
                    .child(PopoverDescription::new("Set the dimensions for the layer.").build(theme))
                    .build(theme),
            )
            .child(
                row()
                    .w_full()
                    .mt(12.0)
                    .items_center()
                    .gap(16.0)
                    .child(Label::new("Width").build(theme))
                    .child(Input::new().aria_label("Width").value(&state.name).class("h-8 min-w-0 flex-1").on_edit(|s: &mut State| &mut s.name).build(theme)),
            ),
    )
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

## Examples

### Offset

```rust
use shadcn_rune::components::{Button, Popover};

Popover::new("offset")
    .aria_label("Offset")
    .open(state.open)
    .side_offset(12.0)
    .trigger(Button::new("Open").build(theme))
    .child(text("Further away"))
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

## Differences from React

`open` is the caller's state; `Popover::on_open_change` reports the trigger's press, Escape and
a press outside. The surface is a modal: focus moves into it and goes back to the trigger on
close, and a press outside closes it but is swallowed, where Radix lets it through to the control
it landed on. `build` returns the trigger for the page and pushes the surface into `layer`.

## API reference

### `Popover`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> Popover` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `side(side: Side) -> Self` | Which side of the trigger or window it appears on. |
| `align(align: Align) -> Self` | Alignment against the trigger (`start`, `center`, `end`). |
| `side_offset(side_offset: f32) -> Self` | Gap between the trigger and the popup, in points. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `trigger(trigger: El) -> Self` | The element that opens it. |
| `child(child: El) -> Self` | Adds one child element. |
| `on_open_change<S: 'static>(f: impl Fn(&mut S, bool) + 'static) -> Self` | Called when it opens or closes (trigger press, Escape, outside press). |
| `build(theme: &Theme, layer: &mut Vec<El>) -> El` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |

### `PopoverHeader`

Base classes: `flex flex-col gap-1 text-sm`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `PopoverTitle`

Base classes: `text-sm font-medium`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `PopoverDescription`

Base classes: `text-sm text-muted-foreground`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
