An opinionated toast component.

## Usage

The list of toasts is your state: add a `Toast` to show one, drop it to hide it. `Toaster` stacks them at the bottom right of the window and shows at most three. The button below also sets a deadline with `tx.wake_at`; the site's `AppSpec::poll` drops the toast when it passes.

```rust
use shadcn_rune::components::{Button, Toast, Toaster, Variant};

Toaster::new()
    .toasts(state.open.then(|| {
        Toast::new("saved", "Event has been created")
            .description("Sunday, December 03, 2023 at 9:00 AM")
            .on_action("Undo", |s: &mut State| s.open = false)
    }))
    .build(theme, layer);

Button::new("Show Toast")
    .variant(Variant::Outline)
    .on_press_tx(|s: &mut State, tx| {
        s.open = true;
        s.due = (tx.clock() + 4.0) as f32;
        tx.wake_at(tx.clock() + 4.0);
    })
    .build(theme)
```

## Examples

### Types

`ToastKind::Success`, `Info`, `Warning`, `Error` and `Loading` (a spinning icon).

```rust
use shadcn_rune::components::{Button, Toast, ToastKind, Toaster, Variant};

Toaster::new()
    .toasts(state.open.then(|| Toast::new("success", "Event has been created").kind(ToastKind::Success)).into_iter().chain(
        state.open.then(|| Toast::new("info", "Be at the area 10 minutes before the event time").kind(ToastKind::Info)),
    ).chain(state.open.then(|| Toast::new("loading", "Uploading...").kind(ToastKind::Loading))))
    .build(theme, layer);

Button::new("Show Toasts")
    .variant(Variant::Outline)
    .on_press_tx(|s: &mut State, tx| {
        s.open = true;
        s.due = (tx.clock() + 4.0) as f32;
        tx.wake_at(tx.clock() + 4.0);
    })
    .build(theme)
```
