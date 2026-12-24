Bar, line, area and pie charts.

## Usage

Give the chart its kind, its series and its data: one `(label, values)` row per category, with one value per series. The hovered category (shown in the tooltip) is your state.

```rust
use rune::oklch;
use shadcn_ui_rs::components::{Chart, ChartKind, ChartSeries};

Chart::new(
    ChartKind::Bar,
    vec![ChartSeries::new("Desktop", oklch(0.55, 0.2, 260.0)), ChartSeries::new("Mobile", oklch(0.7, 0.15, 160.0))],
    vec![
        ("January".to_string(), vec![186.0, 80.0]),
        ("February".to_string(), vec![305.0, 200.0]),
        ("March".to_string(), vec![237.0, 120.0]),
    ],
)
.size(300.0, 200.0)
.legend(true)
.active(state.hover)
.on_active(|s: &mut State, i: Option<usize>| s.hover = i)
.build(theme)
```

## Examples

### Line

```rust
use rune::oklch;
use shadcn_ui_rs::components::{Chart, ChartKind, ChartSeries};

Chart::new(ChartKind::Line, vec![ChartSeries::new("Desktop", oklch(0.55, 0.2, 260.0))], vec![("Jan".to_string(), vec![1.0]), ("Feb".to_string(), vec![3.0]), ("Mar".to_string(), vec![2.0])])
    .size(300.0, 200.0)
    .margin_x(12.0)
    .active(state.hover)
    .on_active(|s: &mut State, i: Option<usize>| s.hover = i)
    .build(theme)
```

### Area

```rust
use rune::oklch;
use shadcn_ui_rs::components::{Chart, ChartKind, ChartSeries};

Chart::new(ChartKind::Area, vec![ChartSeries::new("Desktop", oklch(0.55, 0.2, 260.0))], vec![("Jan".to_string(), vec![1.0]), ("Feb".to_string(), vec![3.0])])
    .size(300.0, 200.0)
    .margin_x(12.0)
    .active(state.hover)
    .on_active(|s: &mut State, i: Option<usize>| s.hover = i)
    .build(theme)
```

### Y axis and stacked bars

`y_axis(true)` adds the value labels, `stacked(true)` is `stackId` on every bar series.

```rust
use rune::oklch;
use shadcn_ui_rs::components::{Chart, ChartKind, ChartSeries};

Chart::new(
    ChartKind::Bar,
    vec![ChartSeries::new("Desktop", oklch(0.55, 0.2, 260.0)), ChartSeries::new("Mobile", oklch(0.7, 0.15, 160.0))],
    vec![("Jan".to_string(), vec![186.0, 80.0]), ("Feb".to_string(), vec![305.0, 200.0]), ("Mar".to_string(), vec![237.0, 120.0])],
)
.size(300.0, 200.0)
.y_axis(true)
.stacked(true)
.active(state.hover)
.on_active(|s: &mut State, i: Option<usize>| s.hover = i)
.build(theme)
```

### Pie

One slice per row: `series[i]` names and colours slice `i`, and the row's first value is its size. `donut(0.6)` cuts the hole.

```rust
use rune::oklch;
use shadcn_ui_rs::components::{Button, Chart, ChartKind, ChartSeries, Variant};

let pie = Chart::new(
    ChartKind::Pie,
    vec![ChartSeries::new("Chrome", oklch(0.55, 0.2, 260.0)), ChartSeries::new("Safari", oklch(0.7, 0.15, 160.0)), ChartSeries::new("Firefox", oklch(0.75, 0.15, 60.0))],
    vec![("Chrome".to_string(), vec![275.0]), ("Safari".to_string(), vec![200.0]), ("Firefox".to_string(), vec![187.0])],
)
.size(240.0, 260.0)
.donut(if state.on { 0.0 } else { 0.6 })
.build(theme);
let button = Button::new(if state.on { "Cut a hole" } else { "Fill the hole" }).variant(Variant::Outline).on_press(|s: &mut State| s.on = !s.on);
col().items_center().gap(12.0).child(pie).child(button.build(theme))
```
