# Sonner

Port of the shadcn/ui [Sonner](https://ui.shadcn.com/docs/components/sonner) component. Source: [`sonner.rs`](../../crates/shadcn-rune/src/components/sonner.rs).

![Sonner](../screenshots/scenes/sonner.png)

_The `sonner` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{Toast, ToastKind, Toaster};
```

## Usage

From the gallery (`examples/gallery/src/extras.rs`):

```rust
Toaster::new()
    .toasts(state.toasts.iter().map(|t| {
        let id = t.id;
        let mut toast = Toast::new(format!("toast-{id}"), t.title).kind(t.kind);
        if let Some(description) = t.description {
            toast = toast.description(description);
        }
        if t.undo {
            toast = toast.on_action("Undo", move |s: &mut App| s.extras.toasts.retain(|t| t.id != id));
        }
        toast
    }))
    .build(theme, layer)
```

## Notes

``sonner.tsx`(https://github.com/shadcn-ui/ui/blob/main/apps/v4/registry/new-york-v4/ui/sonner.tsx)` and sonner's own styles.

The list of toasts is the caller's state: push a `Toast` to show one, drop it (from
`Toast::on_action` or its own timer) to hide it. `Toaster::build` pushes the stack into
`layer`, bottom right, newest last, like `<Toaster expand />`: sonner's default stack (older
toasts peeking behind the newest, expanding on hover) is not drawn, and there is no swipe to
dismiss, pause on hover or enter animation. The 4 s timeout is the caller's (a deadline on its
toast data, fired from `AppSpec::poll`). Like sonner, it shows at most three. The toast's font is sonner's
13 px in the app's font (sonner uses the system's).

## API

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
