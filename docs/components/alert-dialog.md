# Alert Dialog

Port of the shadcn/ui [Alert Dialog](https://ui.shadcn.com/docs/components/alert-dialog) component. Source: [`alert_dialog.rs`](../../crates/shadcn-rune/src/components/alert_dialog.rs).

![Alert Dialog](../screenshots/scenes/alert.png)

_The `alert` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{AlertDialog, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogMedia, AlertDialogSize, AlertDialogTitle};
```

## Usage

From the gallery (`examples/gallery/src/sheets.rs`):

```rust
AlertDialog::new("alert")
    .open(state.alert)
    .on_close(|s: &mut App| s.sheets.alert = false)
    .child(
        AlertDialogHeader::new()
            .child(AlertDialogTitle::new("Are you absolutely sure?").build(theme))
            .child(
                AlertDialogDescription::new(
                    "This action cannot be undone. This will permanently delete your account and remove your data from our servers.",
                )
                .build(theme),
            )
            .build(theme),
    )
    .child(
        AlertDialogFooter::new()
            .child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut App| s.sheets.alert = false).build(theme))
            .child(Button::new("Continue").on_press(|s: &mut App| s.sheets.alert = false).build(theme))
            .build(theme),
    )
    .build(theme, layer)
```

## Notes

A `Dialog` without the close button whose scrim does not dismiss it: the caller closes it from
its Cancel and Action buttons (`AlertDialog::on_close` runs for Escape). `sm:` classes are taken
as met (desktop widths); `group-data-[size=…]` styles are applied by hand from `AlertDialogSize`,
so pass the same size to the header, title, description and footer.

## API

### `AlertDialog`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> AlertDialog` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `size(size: AlertDialogSize) -> Self` | The `size` prop. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `on_close<S: 'static>(f: impl Fn(&mut S) + Clone + 'static) -> Self` | Called when it is dismissed. |
| `build(theme: &Theme, layer: &mut Vec<El>)` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |

### `AlertDialogSize`

Variants: `Default`, `Sm`.

### `AlertDialogHeader`

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `size(size: AlertDialogSize) -> Self` | The `size` prop. |
| `media(media: El) -> Self` | Sets `media`. |
| `child(child: El) -> Self` | Adds one child element. |
| `build(_theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `AlertDialogFooter`

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `size(size: AlertDialogSize) -> Self` | The `size` prop. |
| `child(child: El) -> Self` | Adds one child element. |
| `build(_theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
