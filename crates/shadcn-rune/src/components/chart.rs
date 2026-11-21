//! shadcn/ui `Chart`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/chart.tsx` for the
//! charts its examples start from: a grouped bar chart, a `LineChart` and an `AreaChart`
//! (recharts, `type="natural"`) with `CartesianGrid`, an `XAxis`, `ChartTooltip` and `ChartLegend`.
//!
//! The container is `aspect-video` by default ([`Chart::size`] sets both sides). The active
//! category (the tooltip's index) is the caller's state: hovering a category reports it through
//! [`Chart::on_active`]. Layout follows recharts: no margins but `margin_top` and `margin_x`, a
//! 30 pt axis, a 28 pt legend; bars split a band 10% / 80% / 10% with a 4 pt gap, lines and areas
//! put the first point on the left margin and the last on the right. Gaps: no pie or radar, Y
//! axis or stacked series, and bars, lines and areas animate in over recharts' 1500 ms but not when the data changes; ticks are rounded as recharts' default ticks are, and
//! negative bars draw nothing.

use std::rc::Rc;

use rune::{Color, Edge, El, LineCap, Path, Shape, TextStyle, Transition, canvas, col, el, row, text};

use crate::theme::Theme;

/// The axis row recharts reserves: a 10 pt `tickMargin` and the 12 px tick text.
const AXIS: f32 = 30.0;
const LEGEND: f32 = 28.0;
const BAR_GAP: f32 = 4.0;
const TICKS: usize = 5;

/// One `ChartConfig` entry: a series' key, label and colour.
#[derive(Clone, Debug)]
pub struct ChartSeries {
    pub label: String,
    pub color: Color,
}

impl ChartSeries {
    pub fn new(label: impl Into<String>, color: Color) -> ChartSeries {
        ChartSeries { label: label.into(), color }
    }
}

type Hover = Rc<dyn Fn(El, Option<usize>) -> El>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartKind {
    #[default]
    Bar,
    /// `<Line type="natural" strokeWidth={2} dot>`.
    Line,
    /// `<Area type="natural" fillOpacity={0.4}>`.
    Area,
}

pub struct Chart {
    kind: ChartKind,
    margin_x: f32,
    series: Vec<ChartSeries>,
    data: Vec<(String, Vec<f32>)>,
    size: (f32, f32),
    margin_top: f32,
    legend: bool,
    active: Option<usize>,
    hover: Option<Hover>,
}

impl Chart {
    /// `data`: a category label and one value per series.
    pub fn new(kind: ChartKind, series: Vec<ChartSeries>, data: Vec<(String, Vec<f32>)>) -> Chart {
        Chart { kind, margin_x: 0.0, series, data, size: (450.0, 450.0 * 9.0 / 16.0), margin_top: 0.0, legend: true, active: None, hover: None }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    /// `margin={{ top }}`.
    pub fn margin_top(mut self, top: f32) -> Self {
        self.margin_top = top;
        self
    }

    /// `margin={{ left, right }}` (the shadcn line and area examples use 12).
    pub fn margin_x(mut self, x: f32) -> Self {
        self.margin_x = x;
        self
    }

    /// `<ChartLegend content={<ChartLegendContent />} />`.
    pub fn legend(mut self, legend: bool) -> Self {
        self.legend = legend;
        self
    }

    /// The category whose tooltip shows (`defaultIndex`, or the pointer's).
    pub fn active(mut self, active: Option<usize>) -> Self {
        self.active = active;
        self
    }

    pub fn on_active<S: 'static>(mut self, f: impl Fn(&mut S, Option<usize>) + 'static) -> Self {
        let f = Rc::new(f);
        self.hover = Some(Rc::new(move |el, index| {
            let f = f.clone();
            el.on_hover_change(move |s: &mut S, hovered, _| f(s, hovered.then_some(index).flatten()))
        }));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let c = &theme.colors;
        let (w, h) = self.size;
        let plot_h = h - self.margin_top - AXIS - if self.legend { LEGEND } else { 0.0 };
        let (step, max) = nice_scale(self.data.iter().flat_map(|(_, v)| v.iter().copied()).fold(0.0, f32::max));
        let n = self.data.len().max(1);
        let bars = self.kind == ChartKind::Bar;
        // Bars sit in `n` bands; lines and areas put point `i` on a point scale across the margins.
        let (left, plot_w) = if bars { (0.0, w) } else { (self.margin_x, w - 2.0 * self.margin_x) };
        let band = if bars { plot_w / n as f32 } else { plot_w / (n.max(2) - 1) as f32 };
        let center = |i: usize| if bars { (i as f32 + 0.5) * band } else if n == 1 { left + plot_w / 2.0 } else { left + i as f32 * band };
        let y_of = |v: f32| self.margin_top + plot_h * (1.0 - v.max(0.0) / max);
        // The root holds: a node that rides a fading parent would not play its own draw-on.
        let mut chart = el().w(w).h(h).transition(Transition::none()).role("img").label(match self.kind {
            ChartKind::Bar => "Bar chart",
            ChartKind::Line => "Line chart",
            ChartKind::Area => "Area chart",
        });
        let font = TextStyle::new(12.0, 400.0).lh(16.0);
        let active = self.active.filter(|i| *i < self.data.len());

        // The active band's cursor, then `CartesianGrid vertical={false}`: `stroke-border/50` lines.
        if let (Some(i), true) = (active, bars) {
            chart = chart.child(el().absolute(i as f32 * band, self.margin_top).w(band).h(plot_h).fill(c.muted));
        }
        for t in 0..TICKS {
            let y = self.margin_top + plot_h * (1.0 - t as f32 * step / max);
            chart = chart.child(el().absolute(left, y.min(h - 1.0)).w(plot_w).h(1.0).fill(c.border.alpha(c.border.a * 0.5)));
        }

        if bars {
            // The bars: 10% of the band each side, `radius={4}` on every corner.
            let inner = band * 0.8;
            let bar_w = ((inner - BAR_GAP * (self.series.len() as f32 - 1.0)) / self.series.len() as f32).max(1.0);
            for (i, (_, values)) in self.data.iter().enumerate() {
                for (s, value) in values.iter().enumerate().take(self.series.len()) {
                    let bar_h = plot_h * value.max(0.0) / max;
                    let x = i as f32 * band + band * 0.1 + s as f32 * (bar_w + BAR_GAP);
                    // recharts grows each bar from the axis over its default `animationDuration` of 1500 ms on `ease`
                    // (a 1.5 s spring has the same 10 / 50 / 90 % times): the bar rises into a clip of its own size.
                    let bar = el().w(bar_w).h(bar_h).radius(4.0).fill(self.series[s].color).transition(Transition::move_edge(Edge::Bottom).springs(crate::motion::pair(1.5, 0.15)));
                    chart = chart.child(el().absolute(x, self.margin_top + plot_h - bar_h).w(bar_w).h(bar_h).clip_rounded(0.0).transition(Transition::none()).child(bar));
                }
            }
        } else {
            for (s, series) in self.series.iter().enumerate() {
                let points: Vec<[f32; 2]> = self.data.iter().enumerate().map(|(i, (_, v))| [center(i), y_of(v.get(s).copied().unwrap_or(0.0))]).collect();
                if points.is_empty() {
                    continue;
                }
                let curve = natural(&points);
                let mut shape = Shape::new();
                if self.kind == ChartKind::Area {
                    // The fill closes down to the axis, the stroke (1 px) is the curve alone.
                    let base = self.margin_top + plot_h;
                    let (first, last) = (points[0], points[points.len() - 1]);
                    shape = shape.fill_path(&curve.clone().line_to([last[0], base]).line_to([first[0], base]).close(), series.color.alpha(0.4)).stroke_path(&curve, 1.0, LineCap::Butt, series.color);
                } else {
                    shape = shape.stroke_path(&curve, 2.0, LineCap::Butt, series.color);
                }
                // A line draws itself on (recharts' stroke-dasharray animation), over 1500 ms, and an area's fill follows the
                // stroke in. Not a wipe: a mask layer blanks the CPU painter that browsers without WebGPU use.
                let on = Transition::draw().springs(crate::motion::pair(1.5, 0.15));
                chart = chart.child(canvas(shape.view_box(w, h)).absolute(0.0, 0.0).w(w).h(h).transition(on));
                // `dot` on lines: r 3 with the line's 2 px stroke; areas show only the active one.
                let dots = match (self.kind, active) {
                    (ChartKind::Line, _) => points.clone(),
                    (_, Some(i)) => vec![points[i]],
                    _ => Vec::new(),
                };
                for p in &dots {
                    chart = chart.child(el().absolute(p[0] - 4.0, p[1] - 4.0).w(8.0).h(8.0).radius(4.0).fill(series.color));
                }
            }
        }

        for (i, (label, _)) in self.data.iter().enumerate() {
            // `XAxis tickFormatter={(v) => v.slice(0, 3)}`: centred, 10 pt below the plot.
            let short: String = label.chars().take(3).collect();
            chart = chart.child(
                row().absolute(center(i) - band / 2.0, self.margin_top + plot_h + 13.0).w(band).justify_center().child(text(short).font(font).color(c.muted_foreground).single_line().a11y_hidden()),
            );
            if let Some(hover) = &self.hover {
                // The edge regions are clipped, not shifted, so neighbours never overlap.
                let (x0, x1) = ((center(i) - band / 2.0).max(0.0), (center(i) + band / 2.0).min(w));
                chart = chart.child(hover(el().absolute(x0, self.margin_top).w(x1 - x0).h(plot_h), Some(i)));
            }
        }

        if self.legend {
            // `flex items-center justify-center gap-4 pt-3`, items `gap-1.5` with an 8 pt swatch.
            let mut items = row().gap(16.0).items_center();
            for series in &self.series {
                items = items.child(
                    row().gap(6.0).items_center().child(el().w(8.0).h(8.0).radius(2.0).fill(series.color)).child(text(series.label.clone()).font(font).color(c.foreground).single_line()),
                );
            }
            chart = chart.child(row().absolute(0.0, h - LEGEND + 12.0).w(w).h(16.0).justify_center().child(items));
        }

        if let Some(i) = active {
            let (label, values) = &self.data[i];
            // recharts flips the tooltip to the pointer's left when it would overflow; its width is
            // not known here, so `min-w-[8rem]` stands in (shortcut: wider tooltips flip late).
            let card = tooltip(theme, label, &self.series, values);
            let x = center(i) + 10.0;
            chart = chart.child(if x + 128.0 > w {
                row().absolute(0.0, self.margin_top + 17.0).w((center(i) - 10.0).max(0.0)).justify_end().child(card)
            } else {
                card.absolute(x, self.margin_top + 17.0)
            });
        }
        chart
    }
}

/// d3's `curveNatural` (recharts' `type="natural"`) through `points`, as cubic segments.
fn natural(points: &[[f32; 2]]) -> Path {
    let mut path = Path::new().move_to(points[0]);
    if points.len() < 3 {
        return points[1..].iter().fold(path, |p, q| p.line_to(*q));
    }
    let xs: Vec<f32> = points.iter().map(|p| p[0]).collect();
    let ys: Vec<f32> = points.iter().map(|p| p[1]).collect();
    let (x0, x1) = control_points(&xs);
    let (y0, y1) = control_points(&ys);
    for i in 0..points.len() - 1 {
        path = path.cubic_to([x0[i], y0[i]], [x1[i], y1[i]], points[i + 1]);
    }
    path
}

/// d3-shape's `natural.js` `controlPoints`: the tridiagonal solve for one coordinate.
fn control_points(x: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let n = x.len() - 1;
    let (mut a, mut b, mut r) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    (a[0], b[0], r[0]) = (0.0, 2.0, x[0] + 2.0 * x[1]);
    for i in 1..n - 1 {
        (a[i], b[i], r[i]) = (1.0, 4.0, 4.0 * x[i] + 2.0 * x[i + 1]);
    }
    (a[n - 1], b[n - 1], r[n - 1]) = (2.0, 7.0, 8.0 * x[n - 1] + x[n]);
    for i in 1..n {
        let m = a[i] / b[i - 1];
        b[i] -= m;
        r[i] -= m * r[i - 1];
    }
    a[n - 1] = r[n - 1] / b[n - 1];
    for i in (0..n - 1).rev() {
        a[i] = (r[i] - a[i + 1]) / b[i];
    }
    b[n - 1] = (x[n] + a[n - 1]) / 2.0;
    for i in 0..n - 1 {
        b[i] = 2.0 * x[i + 1] - a[i + 1];
    }
    (a, b)
}

/// One `shadow-xl` layer.
fn shadow(y: f32, blur: f32, spread: f32) -> rune::Shadow {
    rune::Shadow { x: 0.0, y, blur, spread, color: Color::BLACK.alpha(0.1), inset: false }
}

/// `value.toLocaleString()`: thousands separators (en-US), fractions as they are.
fn group_digits(value: f32) -> String {
    let text = format!("{value}");
    let (int, rest) = text.split_once('.').map_or((text.as_str(), String::new()), |(i, f)| (i, format!(".{f}")));
    let (sign, digits) = int.strip_prefix('-').map_or(("", int), |d| ("-", d));
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    format!("{sign}{out}{rest}")
}

/// `ChartTooltipContent`: `min-w-[8rem] rounded-lg border bg-background px-2.5 py-1.5 text-xs shadow-xl`.
fn tooltip(theme: &Theme, label: &str, series: &[ChartSeries], values: &[f32]) -> El {
    let c = &theme.colors;
    // `text-xs` gives the title 16 pt; the rows are `leading-none`, 12 pt.
    let font = TextStyle::new(12.0, 400.0).lh(12.0);
    let mut card = col()
        .min_w(128.0)
        .gap(6.0)
        .px(10.0)
        // Measured against the browser: the rows sit 1.5 pt higher than a plain `py-1.5` puts them.
        .pt(4.5)
        .pb(7.5)
        .fill(c.background)
        .border(1.0, c.border.alpha(c.border.a * 0.5))
        .border_layout()
        .radius(theme.radius_lg())
        .box_shadow(shadow(20.0, 25.0, -5.0))
        .box_shadow(shadow(8.0, 10.0, -6.0))
        .child(text(label.to_string()).font(TextStyle::new(12.0, 500.0).lh(16.0)).color(c.foreground).single_line());
    for (s, value) in series.iter().zip(values) {
        // `h-2.5 w-2.5 rounded-[2px]` dot, the label muted, the value `font-mono font-medium tabular-nums`.
        card = card.child(
            row().w_full().gap(8.0).items_center().child(el().w(10.0).h(10.0).radius(2.0).fill(s.color)).child(
                row().grow(1.0).justify_between().gap(16.0).child(text(s.label.clone()).font(font).color(c.muted_foreground).single_line()).child(
                    text(group_digits(*value)).font(TextStyle::new(12.0, 500.0).lh(12.0).mono()).color(c.foreground).single_line(),
                ),
            ),
        );
    }
    card
}

/// Tick step and the axis maximum for `TICKS` ticks from 0 over `max` (305 → 80, 320).
fn nice_scale(max: f32) -> (f32, f32) {
    if max <= 0.0 {
        return (1.0, (TICKS - 1) as f32);
    }
    // recharts' `getFormatStep`: a tenth of the leading digit for one digit, a 20th for more.
    let raw = max / (TICKS - 1) as f32;
    let digits = raw.log10().floor() + 1.0;
    let unit = 10f32.powf(digits);
    let scale = if digits == 1.0 { 0.1 } else { 0.05 };
    let step = (raw / unit / scale).ceil() * scale * unit;
    (step, step * (TICKS - 1) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_rounds_the_step_up_to_one_digit() {
        assert_eq!(nice_scale(305.0), (80.0, 320.0));
        assert_eq!(nice_scale(100.0), (25.0, 100.0));
        assert_eq!(nice_scale(1000.0), (250.0, 1000.0));
        assert_eq!(nice_scale(0.0), (1.0, 4.0));
    }

    #[test]
    fn natural_curve_passes_through_the_points_with_d3_controls() {
        // d3: three points on a line give control points a third and two thirds along each span.
        let (a, b) = control_points(&[0.0, 3.0, 6.0]);
        assert_eq!((a, b), (vec![1.0, 4.0], vec![2.0, 5.0]));
    }

    #[test]
    fn values_get_thousands_separators() {
        assert_eq!(group_digits(305.0), "305");
        assert_eq!(group_digits(1234.0), "1,234");
        assert_eq!(group_digits(-1234567.5), "-1,234,567.5");
    }

    #[test]
    fn builds_with_and_without_a_tooltip() {
        for theme in [Theme::light(), Theme::dark()] {
            let series = vec![ChartSeries::new("Desktop", Color::BLACK), ChartSeries::new("Mobile", Color::WHITE)];
            let data = vec![("January".to_string(), vec![186.0, 80.0]), ("February".to_string(), vec![305.0, 200.0])];
            for kind in [ChartKind::Bar, ChartKind::Line, ChartKind::Area] {
                let _ = Chart::new(kind, series.clone(), data.clone()).build(&theme);
            // Empty and one-point data must not panic.
            let _ = Chart::new(kind, series.clone(), Vec::new()).active(Some(0)).build(&theme);
            let _ = Chart::new(kind, series.clone(), data[..1].to_vec()).active(Some(0)).build(&theme);
                let _ = Chart::new(kind, series.clone(), data.clone()).active(Some(1)).margin_top(70.0).margin_x(12.0).on_active(|_: &mut (), _| {}).build(&theme);
            }
        }
    }
}
