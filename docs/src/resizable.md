Accessible resizable panel groups and layouts with keyboard support.

## Usage

Panel sizes (percentages) are your state; `on_resize` reports the new ones while a handle is dragged. Give the group its `length` in points along its axis.

```rust
use shadcn_rune::components::ResizablePanelGroup;

ResizablePanelGroup::new()
    .sizes(&[50.0, 50.0])
    .length(448.0)
    .class("max-w-md rounded-lg border")
    .panel(50.0, text("One"))
    .handle(true)
    .panel(50.0, text("Two"))
    .on_resize(|s: &mut State, sizes: Vec<f32>| s.num = sizes[0])
    .build(theme)
```

## Examples

### Vertical

```rust
use shadcn_rune::components::ResizablePanelGroup;

ResizablePanelGroup::new()
    .vertical(true)
    .length(200.0)
    .class("h-[200px]")
    .panel(25.0, text("Header"))
    .handle(false)
    .panel(75.0, text("Content"))
    .build(theme)
```
