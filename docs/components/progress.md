# Progress

Displays an indicator showing the completion progress of a task.

Rust port of the shadcn/ui Progress. Source: [`progress.rs`](../../crates/shadcn-rune/src/components/progress.rs).

![Progress](../screenshots/scenes/display.png)

_Shown in the `display` gallery scene (full page, click to open)._

## Usage

`value` is a percentage from 0 to 100.

```rust
use shadcn_rune::components::Progress;

Progress::new().value(60.0).class("w-[60%]").build(theme)
```

## Differences from React

The web indicator is a full-width bar translated left by the remaining percentage; Rune has no
relative transform on a layout box, so the indicator takes the value's fraction of the track
instead. The width change lands on Rune's layout spring, which is what `transition-all` does on
the web.

## API reference

### `Progress`

A progress bar. `value` is 0–100; it is clamped.

| Method | Description |
|---|---|
| `new() -> Progress` | Creates it with shadcn's defaults. |
| `value(value: f32) -> Self` | The current value. The caller owns this state. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `fraction(&self) -> f32` | Sets `fraction`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
