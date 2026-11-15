# Menu

The menu content shared by the dropdown menu, the context menu and the menubar.

Rust port of the shadcn/ui Menu. Source: [`menu.rs`](../../crates/shadcn-rune/src/components/menu.rs).

## Usage

Build a `Menu` once, then hand it to [`DropdownMenu`](dropdown-menu.md), [`ContextMenu`](context-menu.md) or [`MenubarMenu`](menubar.md).

```rust
use shadcn_rune::{components::{Menu, MenuItem}, icons};

Menu::new()
    .label("My Account")
    .separator()
    .item(MenuItem::new("Profile").icon(&icons::USER).shortcut("⇧⌘P").on_press(|s: &mut State| s.count += 1))
    .item(MenuItem::new("Settings").icon(&icons::SETTINGS))
    .separator()
    .item(MenuItem::new("Log out").destructive())
```

## Examples

### Disabled and inset items

`inset` lines an item up with items that have an icon.

```rust
use shadcn_rune::components::{Menu, MenuItem};

Menu::new().item(MenuItem::new("Disabled").disabled(true)).item(MenuItem::new("Inset").inset())
```

## Differences from React

ported from the `*MenuContent`, `*Item`, `*CheckboxItem`, `*RadioItem`, `*Label`, `*Separator`,
`*Shortcut` and `*Sub*` parts of the three TSX files (they differ in a few classes, see
`MenuKind`).

Handlers are stored type-erased and wired when the owning menu gets its `on_open_change`:
a pressed entry runs its own handler, then closes the menu, as Radix does. A sub menu opens
while its trigger is hovered (caller state plus `MenuSub::on_open_change`) and closes when the
pointer moves to a sibling. Gaps: no keyboard movement, typeahead or scrolling.

## API reference

### `Menu`

The entries of one menu: `DropdownMenuContent`'s children.

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `item(item: MenuItem) -> Self` | Adds one item. |
| `checkbox(item: MenuCheckboxItem) -> Self` | Sets `checkbox`. |
| `radio(item: MenuRadioItem) -> Self` | Sets `radio`. |
| `label(label: impl Into<String>) -> Self` | The text label. |
| `inset_label(label: impl Into<String>) -> Self` | Sets `inset_label`. |
| `separator() -> Self` | Adds a separator. |
| `sub(sub: MenuSub) -> Self` | Sets `sub`. |

### `MenuKind`

Which component's variant of the shared parts to draw.

Variants: `Dropdown`, `Context`, `Menubar`.

### `Press`

An entry's own handler, run before the menu closes.

### `Wire`

Adds the press that runs an entry's handler and closes the menu.

### `MenuItem`

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates it with the given arguments. |
| `shortcut(shortcut: impl Into<String>) -> Self` | Shortcut hint shown at the end of the row. |
| `icon(icon: &'static Icon) -> Self` | Adds an icon. |
| `destructive() -> Self` | Sets `destructive`. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `inset() -> Self` | Adds left padding so it lines up with items that have an icon. |
| `on_press<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Handler run when pressed. Receives the app state. |

### `MenuCheckboxItem`

| Method | Description |
|---|---|
| `new(label: impl Into<String>, checked: bool) -> Self` | Creates it with the given arguments. |
| `shortcut(shortcut: impl Into<String>) -> Self` | Shortcut hint shown at the end of the row. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `on_press<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Handler run when pressed. Receives the app state. |

### `MenuRadioItem`

| Method | Description |
|---|---|
| `new(label: impl Into<String>, checked: bool) -> Self` | Creates it with the given arguments. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `on_press<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Handler run when pressed. Receives the app state. |

### `MenuSub`

| Method | Description |
|---|---|
| `new(label: impl Into<String>, menu: Menu) -> Self` | Creates it with the given arguments. |
| `inset() -> Self` | Adds left padding so it lines up with items that have an icon. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `on_open_change<S: 'static>(f: impl Fn(&mut S, bool) + 'static) -> Self` | Called when it opens or closes (trigger press, Escape, outside press). |

### Functions

| Function | Description |
|---|---|
| `wire<S: 'static>(close: Rc<dyn Fn(&mut S)>) -> Wire` | A wire from a menu's `close` callback, for the owning component's `on_open_change`. |
