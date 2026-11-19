Displays a list of options for the user to pick from, triggered by a button.

## Usage

The chosen value and the open flag are your state. `on_change` takes two handlers: one for a picked value, one for open and close. It is pushed into the overlay `layer`.

```rust
use shadcn_rune::components::Select;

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

### Small

```rust
use shadcn_rune::components::{Select, SelectSize};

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
use shadcn_rune::components::Select;

col()
    .gap(8.0)
    .child(Select::new("off").disabled(true).placeholder("Disabled").build(theme, layer))
    .child(Select::new("bad").invalid(true).placeholder("Invalid").build(theme, layer))
```

### Native

`native(true)` is shadcn's `NativeSelect`: a plain bordered box with a chevron.

```rust
use shadcn_rune::components::Select;

Select::new("status")
    .native(true)
    .class("w-[220px]")
    .value(state.pick.as_deref())
    .item("", "Select status")
    .item("todo", "Todo")
    .item("in-progress", "In Progress")
    .item("done", "Done")
    .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```
