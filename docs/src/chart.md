Beautiful charts: bar, line and area.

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
