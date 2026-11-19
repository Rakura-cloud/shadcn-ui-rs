# Sonner

An opinionated toast component.

Rust port of the shadcn/ui Sonner. Source: [`sonner.rs`](../../crates/shadcn-rune/src/components/sonner.rs).

![Sonner](../screenshots/scenes/sonner.png)

_The `sonner` gallery scene, light theme._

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

## Differences from React

The list of toasts is the caller's state: push a `Toast` to show one, drop it (from
`Toast::on_action` or its own timer) to hide it. `Toaster::build` pushes the stack into
`layer`, bottom right, newest last, like `<Toaster expand />`: sonner's default stack (older
toasts peeking behind the newest, expanding on hover) is not drawn, and there is no swipe to
dismiss, pause on hover or enter animation. The 4 s timeout is the caller's (a deadline on its
toast data, fired from `AppSpec::poll`). Like sonner, it shows at most three. The toast's font is sonner's
13 px in the app's font (sonner uses the system's).

## API reference

### `ToastKind`

Variants: `Default`, `Success`, `Info`, `Warning`, `Error`, `Loading`.

### `Toast`

| Method | Description |
|---|---|
| `new(key: impl Into<String>, title: impl Into<String>) -> Toast` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `description(description: impl Into<String>) -> Self` | The description text. |
| `kind(kind: ToastKind) -> Self` | Sets `kind`. |
| `on_action<S: 'static>(label: impl Into<String>, f: impl Fn(&mut S) + 'static) -> Self` | Handler for `action`. Receives the app state. |

### `Toaster`

| Method | Description |
|---|---|
| `new() -> Toaster` | Creates it with shadcn's defaults. |
| `toasts(toasts: impl IntoIterator<Item = Toast>) -> Self` | Sets `toasts`. |
| `build(theme: &Theme, layer: &mut Vec<El>)` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |
