An image element with a fallback for representing the user.

## Usage

```rust
use shadcn_ui_rs::components::{Avatar, AvatarFallback};

Avatar::new().child(AvatarFallback::new("CN").build(theme)).build(theme)
```

## Examples

### Sizes

```rust
use shadcn_ui_rs::components::{Avatar, AvatarFallback, AvatarSize};

row()
    .gap(12.0)
    .child(Avatar::new().size(AvatarSize::Sm).child(AvatarFallback::new("SM").size(AvatarSize::Sm).build(theme)).build(theme))
    .child(Avatar::new().size(AvatarSize::Default).child(AvatarFallback::new("MD").build(theme)).build(theme))
    .child(Avatar::new().size(AvatarSize::Lg).child(AvatarFallback::new("LG").build(theme)).build(theme))
```

### Opening a menu

```rust
use shadcn_ui_rs::components::{Avatar, AvatarFallback, DropdownMenu, Menu, MenuItem};

let entry = |label: &'static str| MenuItem::new(label).on_press(move |s: &mut State| s.value = label.to_string());
let menu = DropdownMenu::new("avatar-menu")
    .open(state.open)
    .trigger(Avatar::new().child(AvatarFallback::new("CN").build(theme)).build(theme).focusable(true).role("button").label("Account"))
    .menu(Menu::new().label("My Account").separator().item(entry("Profile")).item(entry("Settings")).item(entry("Log out")))
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer);
let picked = if state.value.is_empty() { "Press the avatar" } else { state.value.as_str() };
col().items_center().gap(12.0).child(menu).child(text(picked.to_string()).color(theme.colors.muted_foreground))
```
