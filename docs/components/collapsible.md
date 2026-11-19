# Collapsible

An interactive component which expands and collapses a panel.

Rust port of the shadcn/ui Collapsible. Source: [`collapsible.rs`](../../crates/shadcn-rune/src/components/collapsible.rs).

![Collapsible](../screenshots/scenes/layout.png)

_Shown in the `layout` gallery scene (full page, click to open)._

## Usage

`Collapsible::new(open)` takes the open state. The first `child` is always visible (it is the header, with your trigger in it). Each `content` shows only while open.

```rust
use shadcn_rune::components::{Button, Collapsible, Size, Variant};
use shadcn_rune::icons;

let item = |label: &str| row().w_full().px(16.0).py(8.0).border(1.0, theme.colors.border).border_layout().radius(theme.radius_md()).child(text(label.to_string()));
Collapsible::new(state.open)
    .class("flex w-[350px] flex-col gap-2")
    .child(
        row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(16.0)
            .px(16.0)
            .child(text("@peduarte starred 3 repositories"))
            .child(
                Button::icon_only(&icons::CHEVRONS_UP_DOWN)
                    .aria_label("Toggle")
                    .variant(Variant::Ghost)
                    .size(Size::Icon)
                    .class("size-8")
                    .on_press(|s: &mut State| s.open = !s.open)
                    .build(theme),
            ),
    )
    .child(item("@radix-ui/primitives"))
    .content(item("@radix-ui/colors"))
    .content(item("@stitches/react"))
    .build(theme)
```

## Differences from React

The TSX is three unstyled Radix wrappers. Here the open state is the caller's: pass `open`, put
the always-visible children (the trigger among them, wired by the caller) in `Collapsible::child`
and what `CollapsibleContent` holds in `Collapsible::content`, which exists only while open.

## API reference

### `Collapsible`

| Method | Description |
|---|---|
| `new(open: bool) -> Collapsible` | Creates it with the given arguments. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `content(child: El) -> Self` | The content element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
