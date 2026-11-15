An opinionated toast component.

## Usage

The list of toasts is your state: add a `Toast` to show one, drop it to hide it. `Toaster` stacks them at the bottom right and shows at most three. Dropping a toast after 4 s is up to you, with a deadline checked in `AppSpec::poll`.

```rust
use shadcn_rune::components::{Toast, Toaster};

Toaster::new()
    .toasts([Toast::new("saved", "Event has been created").description("Sunday, December 03, 2023 at 9:00 AM")])
    .build(theme, layer)
```

## Examples

### Types

`ToastKind::Success`, `Info`, `Warning`, `Error` and `Loading` (a spinning icon).

```rust
use shadcn_rune::components::{Toast, ToastKind, Toaster};

Toaster::new()
    .toasts([
        Toast::new("a", "Event has been created").kind(ToastKind::Success),
        Toast::new("b", "Be at the area 10 minutes before the event time").kind(ToastKind::Info),
        Toast::new("c", "Uploading...").kind(ToastKind::Loading),
    ])
    .build(theme, layer)
```

### Action

```rust
use shadcn_rune::components::{Toast, Toaster};

Toaster::new()
    .toasts([Toast::new("undo", "Event has been created").on_action("Undo", |s: &mut State| s.count = 0)])
    .build(theme, layer)
```
