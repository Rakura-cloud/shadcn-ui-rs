# Field

Combine labels, controls, and help text to compose accessible form fields and grouped inputs.

Rust port of the shadcn/ui Field. Source: [`field.rs`](../../crates/shadcn-rune/src/components/field.rs).

![Field](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Usage

```rust
use shadcn_rune::components::{Field, FieldDescription, Input, field_label};

Field::new()
    .child(field_label("Full name").build(theme))
    .child(Input::new().value(&state.name).placeholder("Evil Rabbit").on_edit(|s: &mut State| &mut s.name).build(theme))
    .child(FieldDescription::new("Use your legal name.").build(theme))
    .build(theme)
```

## Examples

### Horizontal

```rust
use shadcn_rune::components::{Checkbox, Field, FieldOrientation, field_label};

Field::new()
    .orientation(FieldOrientation::Horizontal)
    .child(Checkbox::new().aria_label("Accept terms").build(theme))
    .child(field_label("Accept terms").build(theme))
    .build(theme)
```

### Error

```rust
use shadcn_rune::components::{Field, FieldError, Input, field_label};

Field::new()
    .child(field_label("Email").build(theme))
    .child(Input::new().aria_label("Email").value(&state.email).invalid(true).on_edit(|s: &mut State| &mut s.email).build(theme))
    .child(FieldError::new("Enter a valid email address.").build(theme))
    .build(theme)
```

### Field set

```rust
use shadcn_rune::components::{FieldGroup, FieldSet, field_legend_label};

FieldSet::new().legend(field_legend_label("Address").build(theme)).child(FieldGroup::new().build(theme)).build(theme)
```

## Differences from React

`responsive` orientation switches at a 448 px container; Rune has no container queries, so it
is laid out as `vertical` (use `horizontal` where the container is wide). `data-[invalid=true]:
text-destructive` is inherited text colour in CSS; pass `text-destructive` to the label and
description instead. The description's `nth-last-2:-mt-1` tightening is left out.

## API reference

### `Field`

| Method | Description |
|---|---|
| `new() -> Field` | Creates it with shadcn's defaults. |
| `orientation(orientation: Orientation) -> Self` | `horizontal` or `vertical`. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `FieldLegend`

Base classes: `mb-3 font-medium text-base`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `FieldGroup`

Base classes: `flex w-full flex-col gap-7`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `FieldContent`

Base classes: `flex flex-1 flex-col gap-1.5 leading-snug`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `FieldTitle`

Base classes: `flex w-fit items-center gap-2 text-sm leading-snug font-medium`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `FieldDescription`

Base classes: `text-sm leading-normal font-normal text-muted-foreground`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `FieldError`

Base classes: `text-sm font-normal text-destructive`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `FieldSet`

A `<fieldset>`: its `gap-6` runs between the fields, not around the legend, which a browser
lays out on the border, so `FieldSet::legend` (and the description that follows it, which
the TSX pulls up with `[[data-variant=legend]+&]:-mt-1.5`) sit above the gapped fields.

| Method | Description |
|---|---|
| `new() -> FieldSet` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `legend(legend: El) -> Self` | Shows the legend. |
| `description(description: El) -> Self` | The description text. |
| `child(child: El) -> Self` | Adds one child element. |
| `style(&self, theme: &Theme) -> Style` | Applies a `Style` directly. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Orientation`

Variants: `Vertical`, `Horizontal`, `Responsive`.

| Method | Description |
|---|---|
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |

### Functions

| Function | Description |
|---|---|
| `field_legend_label(label: impl Into<String>) -> FieldLegend` | `<FieldLegend variant="label">`. |
| `field_label(label: impl Into<String>) -> Label` | `FieldLabel`: a [`Label`] with `flex w-fit gap-2 leading-snug`. |
| `field_separator(theme: &Theme, label: Option<&str>) -> El` | `FieldSeparator`: a rule, with `label` centred over it on the page background. |
