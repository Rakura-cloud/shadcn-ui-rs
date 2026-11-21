# Chart

Beautiful charts: bar, line, area and pie.

Rust port of the shadcn/ui Chart. Source: [`chart.rs`](../../crates/shadcn-rune/src/components/chart.rs).

![Chart](../screenshots/scenes/chart.png)

_The `chart` gallery scene, light theme._

## Usage

Give the chart its kind, its series and its data: one `(label, values)` row per category, with one value per series. The hovered category (shown in the tooltip) is your state.

```rust
use rune::oklch;
use shadcn_rune::components::{Chart, ChartKind, ChartSeries};

Chart::new(
    ChartKind::Bar,
    vec![ChartSeries::new("Desktop", oklch(0.55, 0.2, 260.0)), ChartSeries::new("Mobile", oklch(0.7, 0.15, 160.0))],
    vec![
        ("January".to_string(), vec![186.0, 80.0]),
        ("February".to_string(), vec![305.0, 200.0]),
        ("March".to_string(), vec![237.0, 120.0]),
    ],
)
.size(448.0, 252.0)
.legend(true)
.active(None)
.on_active(|s: &mut State, i: Option<usize>| s.index = i.unwrap_or(0))
.build(theme)
```

## Examples

### Line

```rust
use rune::oklch;
use shadcn_rune::components::{Chart, ChartKind, ChartSeries};

Chart::new(ChartKind::Line, vec![ChartSeries::new("Desktop", oklch(0.55, 0.2, 260.0))], vec![("Jan".to_string(), vec![1.0]), ("Feb".to_string(), vec![3.0]), ("Mar".to_string(), vec![2.0])])
    .margin_x(12.0)
    .build(theme)
```

### Area

```rust
use rune::oklch;
use shadcn_rune::components::{Chart, ChartKind, ChartSeries};

Chart::new(ChartKind::Area, vec![ChartSeries::new("Desktop", oklch(0.55, 0.2, 260.0))], vec![("Jan".to_string(), vec![1.0]), ("Feb".to_string(), vec![3.0])])
    .margin_x(12.0)
    .build(theme)
```

### Y axis and stacked bars

`y_axis(true)` adds the value labels, `stacked(true)` is `stackId` on every bar series.

```rust
use rune::oklch;
use shadcn_rune::components::{Chart, ChartKind, ChartSeries};

Chart::new(
    ChartKind::Bar,
    vec![ChartSeries::new("Desktop", oklch(0.55, 0.2, 260.0)), ChartSeries::new("Mobile", oklch(0.7, 0.15, 160.0))],
    vec![("Jan".to_string(), vec![186.0, 80.0]), ("Feb".to_string(), vec![305.0, 200.0]), ("Mar".to_string(), vec![237.0, 120.0])],
)
.size(448.0, 252.0)
.y_axis(true)
.stacked(true)
.build(theme)
```

### Pie

One slice per row: `series[i]` names and colours slice `i`, and the row's first value is its size. `donut(0.6)` cuts the hole.

```rust
use rune::oklch;
use shadcn_rune::components::{Chart, ChartKind, ChartSeries};

Chart::new(
    ChartKind::Pie,
    vec![ChartSeries::new("Chrome", oklch(0.55, 0.2, 260.0)), ChartSeries::new("Safari", oklch(0.7, 0.15, 160.0)), ChartSeries::new("Firefox", oklch(0.75, 0.15, 60.0))],
    vec![("Chrome".to_string(), vec![275.0]), ("Safari".to_string(), vec![200.0]), ("Firefox".to_string(), vec![187.0])],
)
.size(300.0, 300.0)
.donut(0.6)
.build(theme)
```

## Differences from React

The container is `aspect-video` by default (`Chart::size` sets both sides). The active
category (the tooltip's index) is the caller's state: hovering a category reports it through
`Chart::on_active`. Layout follows recharts: no margins but `margin_top` and `margin_x`, a
30 pt axis, a 28 pt legend; bars split a band 10% / 80% / 10% with a 4 pt gap, lines and areas
put the first point on the left margin and the last on the right. `Chart::y_axis` adds the
value labels, `Chart::stacked` stacks bar series (`stackId`), and `ChartKind::Pie` is a
`PieChart`: `series[i]` is slice `i`'s label and colour, `data[i].1[0]` its value, and
`Chart::donut` cuts the hole. Gaps: no radar, stacked areas or pie tooltip, and the shapes animate in over
recharts' 1500 ms but not when the data changes; ticks are rounded as recharts' default ticks are, and
negative bars draw nothing.

## API reference

### `Chart`

| Method | Description |
|---|---|
| `new(kind: ChartKind, series: Vec<ChartSeries>, data: Vec<(String, Vec<f32>)>) -> Chart` | Creates it with the given arguments. |
| `size(width: f32, height: f32) -> Self` | The `size` prop. |
| `margin_top(top: f32) -> Self` | Sets `margin_top`. |
| `margin_x(x: f32) -> Self` | Sets `margin_x`. |
| `y_axis(y_axis: bool) -> Self` | Sets `y_axis`. |
| `stacked(stacked: bool) -> Self` | Sets `stacked`. |
| `donut(inner: f32) -> Self` | Sets `donut`. |
| `legend(legend: bool) -> Self` | Shows the legend. |
| `active(active: Option<usize>) -> Self` | Which item is active. The caller owns this state. |
| `on_active<S: 'static>(f: impl Fn(&mut S, Option<usize>) + 'static) -> Self` | Called when the active item changes (hover or arrow keys). |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `ChartSeries`

One `ChartConfig` entry: a series' key, label and colour.

| Method | Description |
|---|---|
| `new(label: impl Into<String>, color: Color) -> ChartSeries` | Creates it with the given arguments. |

### `ChartKind`

Variants: `Bar`, `Line`, `Area`, `Pie`.
