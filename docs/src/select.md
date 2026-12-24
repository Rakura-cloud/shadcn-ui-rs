Displays a list of options for the user to pick from, triggered by a button.

## Usage

The chosen value and the open flag are your state. `on_change` takes two handlers: one for a picked value, one for open and close. It is pushed into the overlay `layer`.

```rust
use shadcn_ui_rs::components::Select;

Select::new("fruit")
    .class("w-[180px]")
    .value(state.pick.as_deref())
    .placeholder("Select a fruit")
    .open(state.open)
    .label("Fruits")
    .item("apple", "Apple")
    .item("banana", "Banana")
    .item("blueberry", "Blueberry")
    .disabled_item("grapes", "Grapes")
    .separator()
    .label("Vegetables")
    .item("carrot", "Carrot")
    .item("potato", "Potato")
    .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

## Examples

### Scrollable

A list taller than 320 pt scrolls.

```rust
use shadcn_ui_rs::components::Select;

Select::new("zones")
    .class("w-[240px]")
    .value(state.pick.as_deref())
    .placeholder("Select a time zone")
    .open(state.open)
    .item("Pacific/Honolulu", "Pacific/Honolulu")
    .item("America/Anchorage", "America/Anchorage")
    .item("America/Los_Angeles", "America/Los_Angeles")
    .item("America/Denver", "America/Denver")
    .item("America/Chicago", "America/Chicago")
    .item("America/New_York", "America/New_York")
    .item("America/Sao_Paulo", "America/Sao_Paulo")
    .item("Atlantic/Azores", "Atlantic/Azores")
    .item("Europe/London", "Europe/London")
    .item("Europe/Paris", "Europe/Paris")
    .item("Europe/Athens", "Europe/Athens")
    .item("Europe/Moscow", "Europe/Moscow")
    .item("Asia/Dubai", "Asia/Dubai")
    .item("Asia/Karachi", "Asia/Karachi")
    .item("Asia/Dhaka", "Asia/Dhaka")
    .item("Asia/Bangkok", "Asia/Bangkok")
    .item("Asia/Shanghai", "Asia/Shanghai")
    .item("Asia/Tokyo", "Asia/Tokyo")
    .item("Australia/Sydney", "Australia/Sydney")
    .item("Pacific/Auckland", "Pacific/Auckland")
    .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

### Small

```rust
use shadcn_ui_rs::components::{Select, SelectSize};

Select::new("small")
    .size(SelectSize::Sm)
    .class("w-[140px]")
    .placeholder("Small")
    .value(state.pick.as_deref())
    .open(state.open)
    .item("a", "Apple")
    .item("b", "Banana")
    .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

### Disabled and invalid

```rust
use shadcn_ui_rs::components::Select;

// The second is invalid until something is picked.
col()
    .gap(8.0)
    .child(Select::new("off").disabled(true).class("w-[180px]").placeholder("Disabled").build(theme, layer))
    .child(
        Select::new("bad")
            .class("w-[180px]")
            .invalid(state.pick.is_none())
            .value(state.pick.as_deref())
            .placeholder("Required")
            .open(state.open)
            .item("light", "Light")
            .item("dark", "Dark")
            .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
            .build(theme, layer),
    )
```

### Native

`native(true)` is shadcn's `NativeSelect`: a plain bordered box with a chevron.

```rust
use shadcn_ui_rs::components::Select;

Select::new("status")
    .native(true)
    .class("w-[220px]")
    .value(Some(state.pick.as_deref().unwrap_or("")))
    .open(state.open)
    .item("", "Select status")
    .item("todo", "Todo")
    .item("in-progress", "In Progress")
    .item("done", "Done")
    .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```
