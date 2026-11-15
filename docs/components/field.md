# Field

Port of the shadcn/ui [Field](https://ui.shadcn.com/docs/components/field) component. Source: [`field.rs`](../../crates/shadcn-rune/src/components/field.rs).

![Field](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLegend, FieldOrientation, FieldSet, FieldTitle, field_label, field_legend_label, field_separator};
```

## Usage

From the gallery (`examples/gallery/src/controls.rs`):

```rust
Field::new()
    .child(field_label("Full name").build(theme))
    .child(Input::new().value(&name).placeholder("Evil Rabbit").build(theme))
    .child(FieldDescription::new("Use your legal name.").build(theme))
    .build(theme)
```

## Notes

`responsive` orientation switches at a 448 px container; Rune has no container queries, so it
is laid out as `vertical` (use `horizontal` where the container is wide). `data-[invalid=true]:
text-destructive` is inherited text colour in CSS; pass `text-destructive` to the label and
description instead. The description's `nth-last-2:-mt-1` tightening is left out.

## API

### `Field`

| Method | Description |
|---|---|
| `new() -> Field` | Creates it with shadcn's defaults. |
| `orientation(orientation: Orientation) -> Self` | `horizontal` or `vertical`. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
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
