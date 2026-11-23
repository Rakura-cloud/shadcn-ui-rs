Used to display textual user input from keyboard.

## Usage

```rust
use shadcn_ui_rs::components::Kbd;

Kbd::new("⌘K").build(theme)
```

## Examples

### Group

```rust
use shadcn_ui_rs::components::{Kbd, KbdGroup};

KbdGroup::new().child(Kbd::new("Ctrl").build(theme)).child(Kbd::new("B").build(theme)).build(theme)
```

### With an icon

Pass an empty label and put the icon in as a child.

```rust
use shadcn_ui_rs::{components::Kbd, icons};

Kbd::new("").child(rune::icon(&icons::SEARCH, 12.0)).build(theme)
```
