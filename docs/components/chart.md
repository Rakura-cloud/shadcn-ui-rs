# Chart

Port of the shadcn/ui [Chart](https://ui.shadcn.com/docs/components/chart) component. Source: [`chart.rs`](../../crates/shadcn-rune/src/components/chart.rs).

![Chart](../screenshots/scenes/chart.png)

_The `chart` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{Chart, ChartKind, ChartSeries};
```

## Usage

From the gallery (`examples/gallery/src/extras.rs`):

```rust
Chart::new(kind, series, data).margin_top(70.0).margin_x(margin_x).active(state.chart_active).on_active(|s: &mut App, i| s.extras.chart_active = i).build(theme)
```

## Notes

charts its examples start from: a grouped bar chart, a `LineChart` and an `AreaChart`
(recharts, `type="natural"`) with `CartesianGrid`, an `XAxis`, `ChartTooltip` and `ChartLegend`.

The container is `aspect-video` by default (`Chart::size` sets both sides). The active
category (the tooltip's index) is the caller's state: hovering a category reports it through
`Chart::on_active`. Layout follows recharts: no margins but `margin_top` and `margin_x`, a
30 pt axis, a 28 pt legend; bars split a band 10% / 80% / 10% with a 4 pt gap, lines and areas
put the first point on the left margin and the last on the right. Gaps: no pie or radar, Y
axis, stacked series or animation; ticks are rounded as recharts' default ticks are, and
negative bars draw nothing.

## API

### `Chart`

| Method | Description |
|---|---|
| `new(kind: ChartKind, series: Vec<ChartSeries>, data: Vec<(String, Vec<f32>)>) -> Chart` | Creates it with the given arguments. |
| `size(width: f32, height: f32) -> Self` | The `size` prop. |
| `margin_top(top: f32) -> Self` | Sets `margin_top`. |
| `margin_x(x: f32) -> Self` | Sets `margin_x`. |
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

Variants: `Bar`, `Line`, `Area`.
