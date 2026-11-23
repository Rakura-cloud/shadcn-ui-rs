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
