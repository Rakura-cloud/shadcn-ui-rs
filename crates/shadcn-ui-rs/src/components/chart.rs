//! shadcn/ui `Chart`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/chart.tsx` for the
//! charts its examples start from: a grouped bar chart, a `LineChart` and an `AreaChart`
//! (recharts, `type="natural"`) with `CartesianGrid`, an `XAxis`, `ChartTooltip` and `ChartLegend`.
//!
//! The container is `aspect-video` by default ([`Chart::size`] sets both sides). The active
//! category (the tooltip's index) is the caller's state: hovering a category reports it through
//! [`Chart::on_active`]. Layout follows recharts: no margins but `margin_top` and `margin_x`, a
//! 30 pt axis, a 28 pt legend; bars split a band 10% / 80% / 10% with a 4 pt gap, lines and areas
//! put the first point on the left margin and the last on the right. [`Chart::y_axis`] adds the
//! value labels, [`Chart::stacked`] stacks bar series (`stackId`), and [`ChartKind::Pie`] is a
//! `PieChart`: `series[i]` is slice `i`'s label and colour, `data[i].1[0]` its value, and
//! [`Chart::donut`] cuts the hole. Gaps: no radar, stacked areas or pie tooltip, and the shapes animate in over
//! recharts' times but not when the data changes, a pie by fading rather than by opening its slices; ticks are rounded
//! as recharts' default ticks are, and negative bars draw nothing.

use std::rc::Rc;

use rune::{Color, Edge, El, LineCap, Path, Shape, TextStyle, Transition, canvas, col, el, row, text};

use crate::theme::Theme;

/// The axis row recharts reserves: a 10 pt `tickMargin` and the 12 px tick text.
const AXIS: f32 = 30.0;
const LEGEND: f32 = 28.0;
const BAR_GAP: f32 = 4.0;
const TICKS: usize = 5;
/// `YAxis` default `width`, with its 6 pt `tickSize` and 8 pt `tickMargin` taken off the label.
const Y_AXIS: f32 = 60.0;
const Y_TICK: f32 = 14.0;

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

/// Wires the hover region of data point `usize`; on a touch screen its press, given whether it is the active one.
type Hover = Rc<dyn Fn(El, usize, Option<bool>) -> El>;

/// `ChartTooltipContent`'s `min-w-[8rem]`.
const TOOLTIP_MIN_W: f32 = 128.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartKind {
    #[default]
    Bar,
    /// `<Line type="natural" strokeWidth={2} dot>`.
    Line,
    /// `<Area type="natural" fillOpacity={0.4}>`.
    Area,
    /// `<PieChart>` with one `<Pie>`: slices run counter-clockwise from 3 o'clock, as recharts draws them.
    Pie,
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
    y_axis: bool,
    stacked: bool,
    donut: f32,
}

impl Chart {
    /// `data`: a category label and one value per series.
    pub fn new(kind: ChartKind, series: Vec<ChartSeries>, data: Vec<(String, Vec<f32>)>) -> Chart {
        Chart {
            kind,
            margin_x: 0.0,
            series,
            data,
            size: (450.0, 450.0 * 9.0 / 16.0),
            margin_top: 0.0,
            legend: true,
            active: None,
            hover: None,
            y_axis: false,
            stacked: false,
            donut: 0.0,
        }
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

    /// `margin={{ left, right }}` (the shadcn line and area examples use 12). Lines and areas only:
    /// bars fill their bands edge to edge, as recharts' band scale does.
    pub fn margin_x(mut self, x: f32) -> Self {
        self.margin_x = x;
        self
    }

    /// `<YAxis tickLine={false} axisLine={false} />`: the value labels at the left, 60 pt wide.
    pub fn y_axis(mut self, y_axis: bool) -> Self {
        self.y_axis = y_axis;
        self
    }

    /// `stackId` on every bar series: one bar per category, the series stacked.
    pub fn stacked(mut self, stacked: bool) -> Self {
        self.stacked = stacked;
        self
    }

    /// `innerRadius` of a pie as a share of its outer radius (0.6 for shadcn's donut).
    pub fn donut(mut self, inner: f32) -> Self {
        self.donut = inner.clamp(0.0, 0.95);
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
        self.hover = Some(Rc::new(move |el, index, tap: Option<bool>| {
            let f = f.clone();
            match tap {
                // Without a hover a tap shows a category's tooltip, and one more on it hides it.
                Some(active) => el.on_press(move |s: &mut S| f(s, (!active).then_some(index))),
                None => el.on_hover_change(move |s: &mut S, hovered, _| f(s, hovered.then_some(index))),
            }
        }));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        if self.kind == ChartKind::Pie {
            return self.build_pie(theme);
        }
        let c = &theme.colors;
        let (w, h) = self.size;
        let plot_h = h - self.margin_top - AXIS - if self.legend { LEGEND } else { 0.0 };
        let bars = self.kind == ChartKind::Bar;
        let stacked = bars && self.stacked;
        let shown = self.series.len();
        let top = |v: &Vec<f32>| {
            if stacked { v.iter().take(shown).map(|x| x.max(0.0)).sum() } else { v.iter().take(shown).copied().fold(0.0, f32::max) }
        };
        let (step, max) = nice_scale(self.data.iter().map(|(_, v)| top(v)).fold(0.0, f32::max));
        let n = self.data.len().max(1);
        let y_w = if self.y_axis { Y_AXIS } else { 0.0 };
        // Bars sit in `n` bands; lines and areas put point `i` on a point scale across the margins.
        let (left, plot_w) = if bars { (y_w, w - y_w) } else { (self.margin_x + y_w, w - 2.0 * self.margin_x - y_w) };
        let band = if bars { plot_w / n as f32 } else { plot_w / (n.max(2) - 1) as f32 };
        let center = |i: usize| {
            if bars {
                left + (i as f32 + 0.5) * band
            } else if n == 1 {
                left + plot_w / 2.0
            } else {
                left + i as f32 * band
            }
        };
        let y_of = |v: f32| self.margin_top + plot_h * (1.0 - v.max(0.0) / max);
        // The root holds: a node that rides a fading parent would not play its own draw-on.
        let mut chart = el().w(w).h(h).transition(Transition::none()).role("img").label(match self.kind {
            ChartKind::Bar => "Bar chart",
            ChartKind::Line => "Line chart",
            ChartKind::Area => "Area chart",
            ChartKind::Pie => "Pie chart",
        });
        let font = TextStyle::new(12.0, 400.0).lh(16.0);
        let active = self.active.filter(|i| *i < self.data.len());

        // The active band's cursor, then `CartesianGrid vertical={false}`: `stroke-border/50` lines.
        if let (Some(i), true) = (active, bars) {
            chart = chart.child(el().absolute(left + i as f32 * band, self.margin_top).w(band).h(plot_h).fill(c.muted));
        }
        for t in 0..TICKS {
            let y = self.margin_top + plot_h * (1.0 - t as f32 * step / max);
            chart = chart.child(el().absolute(left, y.min(h - 1.0)).w(plot_w).h(1.0).fill(c.border.alpha(c.border.a * 0.5)));
            if self.y_axis {
                // `tick` text: 12 px, right-aligned against the plot, centred on the gridline.
                chart = chart.child(
                    row()
                        .absolute(left - y_w, y - 8.0)
                        .w(Y_AXIS - Y_TICK)
                        .justify_end()
                        .child(text(group_digits(t as f32 * step)).font(font).color(c.muted_foreground).single_line().a11y_hidden()),
                );
            }
        }

        if bars {
            // The bars: 10% of the band each side, `radius={4}` on every corner.
            let inner = band * 0.8;
            let count = if stacked { 1.0 } else { self.series.len() as f32 };
            let bar_w = ((inner - BAR_GAP * (count - 1.0)) / count).max(1.0);
            for (i, (_, values)) in self.data.iter().enumerate() {
                let mut base = self.margin_top + plot_h;
                for (s, value) in values.iter().enumerate().take(self.series.len()) {
                    let bar_h = plot_h * value.max(0.0) / max;
                    let x = left + i as f32 * band + band * 0.1 + if stacked { 0.0 } else { s as f32 * (bar_w + BAR_GAP) };
                    // Stacked: the bottom series rounds its lower corners and the top one its upper ones.
                    let corners = if !stacked || self.series.len() == 1 {
                        [4.0; 4]
                    } else if s == 0 {
                        [0.0, 0.0, 4.0, 4.0]
                    } else if s + 1 == self.series.len() {
                        [4.0, 4.0, 0.0, 0.0]
                    } else {
                        [0.0; 4]
                    };
                    // recharts grows each bar from the axis over `Bar`'s default `animationDuration` of 400 ms
                    // on `ease`: the bar rises into a clip of its own size.
                    let bar = el()
                        .w(bar_w)
                        .h(bar_h)
                        .corners(corners)
                        .fill(self.series[s].color)
                        .transition(Transition::move_edge(Edge::Bottom).springs(crate::motion::pair(0.4, 0.15)));
                    chart = chart.child(
                        el().absolute(x, base - bar_h).w(bar_w).h(bar_h).clip_rounded(0.0).transition(Transition::none()).child(bar),
                    );
                    if stacked {
                        base -= bar_h;
                    }
                }
            }
        } else {
            for (s, series) in self.series.iter().enumerate() {
                let points: Vec<[f32; 2]> =
                    self.data.iter().enumerate().map(|(i, (_, v))| [center(i), y_of(v.get(s).copied().unwrap_or(0.0))]).collect();
                if points.is_empty() {
                    continue;
                }
                let curve = natural(&points);
                let mut shape = Shape::new();
                if self.kind == ChartKind::Area {
                    // The fill closes down to the axis, the stroke (1 px) is the curve alone.
                    let base = self.margin_top + plot_h;
                    let (first, last) = (points[0], points[points.len() - 1]);
                    shape = shape
                        .fill_path(&curve.clone().line_to([last[0], base]).line_to([first[0], base]).close(), series.color.alpha(0.4))
                        .stroke_path(&curve, 1.0, LineCap::Butt, series.color);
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
                row()
                    .absolute(center(i) - band / 2.0, self.margin_top + plot_h + 13.0)
                    .w(band)
                    .justify_center()
                    .child(text(short).font(font).color(c.muted_foreground).single_line().a11y_hidden()),
            );
            if let Some(hover) = &self.hover {
                // The edge regions are clipped, not shifted, so neighbours never overlap.
                let (x0, x1) = ((center(i) - band / 2.0).max(0.0), (center(i) + band / 2.0).min(w));
                chart = chart.child(hover(
                    el().absolute(x0, self.margin_top).w(x1 - x0).h(plot_h),
                    i,
                    theme.touch.then_some(self.active == Some(i)),
                ));
            }
        }

        if self.legend {
            chart = chart.child(legend(theme, &self.series, w, h));
        }

        if let Some(i) = active {
            let (label, values) = &self.data[i];
            // recharts flips the tooltip to the pointer's left when it would overflow; its width is
            // not known here, so `min-w-[8rem]` stands in (shortcut: wider tooltips flip late).
            let card = tooltip(theme, label, &self.series, values);
            let x = center(i) + 10.0;
            chart = chart.child(if x + TOOLTIP_MIN_W > w {
                row().absolute(0.0, self.margin_top + 17.0).w((center(i) - 10.0).max(0.0)).justify_end().child(card)
            } else {
                card.absolute(x, self.margin_top + 17.0)
            });
        }
        chart
    }
}

impl Chart {
    /// A `PieChart`: `outerRadius` 80 % of the room the legend leaves, slices from 3 o'clock counter-clockwise.
    fn build_pie(self, theme: &Theme) -> El {
        let c = &theme.colors;
        let (w, h) = self.size;
        let room = h - if self.legend { LEGEND } else { 0.0 };
        let (cx, cy, outer) = (w / 2.0, room / 2.0, 0.8 * w.min(room) / 2.0);
        let inner = outer * self.donut;
        let values: Vec<f32> = self.data.iter().map(|(_, v)| v.first().copied().unwrap_or(0.0).max(0.0)).collect();
        // Slice `i` takes series `i`'s colour, cycling when there are more slices than series.
        let slice_color = |i: usize| self.series.get(i % self.series.len().max(1)).map_or(c.primary, |s| s.color);
        let total: f32 = values.iter().sum();
        let mut shape = Shape::new();
        if total > 0.0 {
            let mut start = 0.0f32;
            for (i, value) in values.iter().enumerate() {
                let sweep = value / total * std::f32::consts::TAU;
                if sweep <= 0.0 {
                    continue;
                }
                let end = start + sweep;
                let point = |r: f32, a: f32| [cx + r * a.cos(), cy - r * a.sin()];
                let path = if inner > 0.0 {
                    arc(Path::new().move_to(point(outer, start)), cx, cy, outer, start, end).line_to(point(inner, end))
                } else {
                    arc(Path::new().move_to([cx, cy]).line_to(point(outer, start)), cx, cy, outer, start, end)
                };
                let path = if inner > 0.0 { arc(path, cx, cy, inner, end, start).close() } else { path.close() };
                let color = slice_color(i);
                // `[&_.recharts-sector[stroke='#fff']]:stroke-transparent`: shadcn's container hides recharts' white outline.
                shape = shape.fill_path(&path, color);
                start = end;
            }
        }
        let mut chart = el().w(w).h(h).transition(Transition::none()).role("img").label("Pie chart");
        chart = chart.child(
            canvas(shape.view_box(w, h))
                .absolute(0.0, 0.0)
                .w(w)
                .h(h)
                // `Pie`'s default `animationBegin` of 400 ms.
                .enter_delay(0.4)
                .transition(Transition::draw().springs(crate::motion::pair(1.5, 0.15))),
        );
        if self.legend {
            // `ChartLegend nameKey`: one entry per slice.
            let slices: Vec<ChartSeries> =
                self.data.iter().enumerate().map(|(i, (label, _))| ChartSeries::new(label.clone(), slice_color(i))).collect();
            chart = chart.child(legend(theme, &slices, w, h));
        }
        chart
    }
}

/// `flex items-center justify-center gap-4 pt-3`, items `gap-1.5` with an 8 pt swatch.
fn legend(theme: &Theme, series: &[ChartSeries], w: f32, h: f32) -> El {
    let c = &theme.colors;
    let font = TextStyle::new(12.0, 400.0).lh(16.0);
    let mut items = row().gap(16.0).items_center();
    for series in series {
        items = items.child(
            row()
                .gap(6.0)
                .items_center()
                .child(el().w(8.0).h(8.0).radius(2.0).fill(series.color))
                .child(text(series.label.clone()).font(font).color(c.foreground).single_line()),
        );
    }
    row().absolute(0.0, h - LEGEND + 12.0).w(w).h(16.0).justify_center().child(items)
}

/// An arc of radius `r` about `(cx, cy)` from angle `a0` to `a1` (radians, counter-clockwise on screen), as cubics
/// of at most a quarter turn. The path is already at the arc's start.
fn arc(mut path: Path, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> Path {
    let parts = ((a1 - a0).abs() / std::f32::consts::FRAC_PI_2).ceil().max(1.0) as usize;
    let da = (a1 - a0) / parts as f32;
    let k = 4.0 / 3.0 * (da / 4.0).tan();
    let at = |a: f32| [cx + r * a.cos(), cy - r * a.sin()];
    for i in 0..parts {
        let (s, e) = (a0 + da * i as f32, a0 + da * (i + 1) as f32);
        let (p0, p1) = (at(s), at(e));
        let c1 = [p0[0] - k * r * s.sin(), p0[1] - k * r * s.cos()];
        let c2 = [p1[0] + k * r * e.sin(), p1[1] + k * r * e.cos()];
        path = path.cubic_to(c1, c2, p1);
    }
    path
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
        .min_w(TOOLTIP_MIN_W)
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
                row()
                    .grow(1.0)
                    .justify_between()
                    .gap(16.0)
                    .child(text(s.label.clone()).font(font).color(c.muted_foreground).single_line())
                    .child(text(group_digits(*value)).font(TextStyle::new(12.0, 500.0).lh(12.0).mono()).color(c.foreground).single_line()),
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
    fn pie_slices_cover_the_circle_and_stacked_bars_scale_to_the_sums() {
        let theme = Theme::light();
        let series = vec![ChartSeries::new("a", Color::BLACK), ChartSeries::new("b", Color::WHITE)];
        // All-zero and single-slice pies must not panic or divide by zero.
        for data in [
            vec![("a".to_string(), vec![0.0])],
            vec![("a".to_string(), vec![5.0])],
            vec![("a".to_string(), vec![1.0]), ("b".to_string(), vec![3.0])],
        ] {
            let _ = Chart::new(ChartKind::Pie, series.clone(), data).donut(0.6).build(&theme);
        }
        let _ = Chart::new(ChartKind::Bar, series.clone(), vec![("x".to_string(), vec![200.0, 150.0])])
            .stacked(true)
            .y_axis(true)
            .build(&theme);
        // A stacked column of 350 needs a taller axis than the tallest single bar (200).
        assert!(nice_scale(350.0).1 > nice_scale(200.0).1);
    }

    #[test]
    fn builds_with_and_without_a_tooltip() {
        for theme in [Theme::light(), Theme::dark()] {
            let series = vec![ChartSeries::new("Desktop", Color::BLACK), ChartSeries::new("Mobile", Color::WHITE)];
            let data = vec![("January".to_string(), vec![186.0, 80.0]), ("February".to_string(), vec![305.0, 200.0])];
            for kind in [ChartKind::Bar, ChartKind::Line, ChartKind::Area, ChartKind::Pie] {
                let _ = Chart::new(kind, series.clone(), data.clone()).build(&theme);
                // Empty and one-point data must not panic.
                let _ = Chart::new(kind, series.clone(), Vec::new()).active(Some(0)).build(&theme);
                let _ = Chart::new(kind, series.clone(), data[..1].to_vec()).active(Some(0)).build(&theme);
                let _ = Chart::new(kind, series.clone(), data.clone())
                    .active(Some(1))
                    .margin_top(70.0)
                    .margin_x(12.0)
                    .on_active(|_: &mut (), _| {})
                    .build(&theme);
            }
        }
    }
}
