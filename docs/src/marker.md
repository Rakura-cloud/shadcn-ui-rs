Displays an inline status, system note, bordered row, or labeled separator in a conversation.

## Usage

`shimmer(true)` sweeps a highlight over the text while something is going on, and `status(true)` has a screen reader say the text when it changes.

```rust
use shadcn_ui_rs::{components::{Button, Marker, Size, Spinner, Variant}, icons};

let marker = if state.on {
    Marker::new("Read 4 files").icon(&icons::CHECK)
} else {
    Marker::new("Reading 4 files").icon_child(Spinner::new().build(theme)).shimmer(true)
};
col()
    .w_full()
    .max_w(320.0)
    .gap(16.0)
    .child(marker.status(true).build(theme))
    .child(Button::new(if state.on { "Again" } else { "Finish" }).variant(Variant::Outline).size(Size::Sm).on_press(|s: &mut State| s.on = !s.on).build(theme).self_start())
```

## Examples

### Variants

```rust
use shadcn_ui_rs::{components::{Marker, MarkerVariant}, icons};

let day = if state.on { "Yesterday" } else { "Today" };
col()
    .w_full()
    .max_w(320.0)
    .gap(16.0)
    .child(Marker::new("Switched to a new branch").icon(&icons::GIT_COMMIT_HORIZONTAL).build(theme))
    .child(Marker::new(day).variant(MarkerVariant::Separator).build(theme))
    .child(Marker::new("Press for the other day").variant(MarkerVariant::Border).icon(&icons::CLOCK).on_press(|s: &mut State| s.on = !s.on).build(theme))
```

### As a button

`on_press` makes the whole marker a button, whose text lights up under the pointer.

```rust
use shadcn_ui_rs::{components::Marker, icons};

Marker::new(format!("Reverted {} times", state.count))
    .icon(&icons::REFRESH_CW)
    .on_press(|s: &mut State| s.count += 1)
    .build(theme)
    .max_w(320.0)
```
