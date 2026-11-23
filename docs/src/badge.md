Displays a badge or a component that looks like a badge.

## Usage

```rust
use shadcn_ui_rs::components::Badge;

Badge::new("Badge").build(theme)
```

## Examples

### Variants

```rust
use shadcn_ui_rs::components::{Badge, BadgeVariant};

row()
    .gap(8.0)
    .child(Badge::new("Default").build(theme))
    .child(Badge::new("Secondary").variant(BadgeVariant::Secondary).build(theme))
    .child(Badge::new("Destructive").variant(BadgeVariant::Destructive).build(theme))
    .child(Badge::new("Outline").variant(BadgeVariant::Outline).build(theme))
    .child(Badge::new("Ghost").variant(BadgeVariant::Ghost).build(theme))
    .child(Badge::new("Link").variant(BadgeVariant::Link).build(theme))
```

### With an icon

```rust
use shadcn_ui_rs::{components::{Badge, BadgeVariant}, icons};

Badge::new("Verified").variant(BadgeVariant::Secondary).icon(&icons::CIRCLE_CHECK).build(theme)
```

### Custom colors

Pass Tailwind classes with `class`. They are merged after the badge's own.

```rust
use shadcn_ui_rs::components::Badge;

Badge::new("8").class("h-5 min-w-5 rounded-full bg-blue-500 px-1 text-white tabular-nums").build(theme)
```
