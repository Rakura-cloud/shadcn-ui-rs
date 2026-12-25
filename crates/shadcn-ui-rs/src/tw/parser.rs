//! Parsing one Tailwind class into a [`Style`], field by field. The last class in a conflicting
//! group wins because each utility writes its own field.

use rune::Color;

use crate::theme::Theme;

use super::{Display, Flow, Items, Justify, Length, ShadowKind, Style};

/// Which utility variant (`hover:`, `dark:`, …) a class is in.
#[derive(Clone, Copy, Default)]
struct Context {
    hover: bool,
    focus: bool,
    disabled: bool,
    /// `has-[>svg]:`.
    svg: bool,
    /// `[&_svg…]:`.
    icon: bool,
}

impl Context {
    /// Returns false when the whole class is dropped: inactive for this theme, or a modifier this
    /// subset does not implement (silently when it is a known one, with a debug warning otherwise).
    fn modifier(&mut self, modifier: &str, class: &str, theme: &Theme) -> bool {
        match modifier {
            "hover" => self.hover = true,
            "focus" | "focus-visible" => self.focus = true,
            "disabled" => self.disabled = true,
            "dark" => {
                if !theme.dark {
                    return false;
                }
            }
            // shortcut: assumes a desktop-width window (>= 768px), as shadcn's docs render;
            // pass the viewport width to the parser if phone layouts need the base classes.
            "sm" | "md" => {}
            "has-[>svg]" => self.svg = true,
            m if m.starts_with("[&_svg") => self.icon = true,
            // Selectors and variants this subset does not implement: the component supplies the
            // style itself. `aria-invalid:` is the component's `invalid` flag (`Theme::invalid_ring`),
            // and `data-[state=…]:` is resolved before parsing by `tw::with_state`.
            "aria-invalid" | "[a&]" | "has-data-[slot=card-action]" | "[.border-b]" | "[.border-t]" | "[&>svg]" | "[&_p]" | "*" => {
                return false;
            }
            // Native-input pseudo elements and sibling/group disabled states: Rune's text field and
            // the components' own `disabled` flags cover them.
            "placeholder"
            | "selection"
            | "file"
            | "peer-disabled"
            | "group-data-[disabled=true]"
            | "data-[disabled]"
            | "first"
            | "last" => return false,
            m if m.starts_with("data-[state=")
                || m.starts_with("data-[orientation=")
                || m.starts_with("data-[size=")
                || m.starts_with("group-data-[size=")
                || m.starts_with("group-has-data-[size=")
                || m.starts_with("data-[slot=") =>
            {
                return false;
            }
            // The chat components' selectors on a parent, a child or their own state: each works them
            // out from the values it is built with.
            "before" | "after" | "motion-reduce" => return false,
            m if ["group-data-[", "group-has-data-[", "has-data-[", "has-[", "in-", "data-[status=", "data-[align=", "data-[variant="]
                .iter()
                .any(|p| m.starts_with(p))
                || ["[a]", "[button", "[&>"].iter().any(|p| m.starts_with(p)) =>
            {
                return false;
            }
            _ => {
                warn(class);
                return false;
            }
        }
        true
    }
}

#[derive(Clone, Copy)]
enum Edge {
    All,
    X,
    Y,
    Top,
    Right,
    Bottom,
    Left,
    MarginAll,
    MarginX,
    MarginY,
    MarginTop,
    MarginRight,
    MarginBottom,
    MarginLeft,
}

pub(crate) fn apply_class(style: &mut Style, class: &str, theme: &Theme) {
    let parts = split_variants(class);
    if parts.is_empty() {
        return;
    }
    let mut ctx = Context::default();
    for modifier in &parts[..parts.len() - 1] {
        if !ctx.modifier(modifier, class, theme) {
            return;
        }
    }
    let utility = parts[parts.len() - 1];
    if ctx.icon {
        if let Some(size) = utility.strip_prefix("size-") {
            style.icon_size = parse_space(size);
        }
        return;
    }
    if ctx.svg {
        if let Some(px) = utility.strip_prefix("px-") {
            style.has_svg_padding = parse_space(px);
        } else if !is_ignored(utility) {
            warn(class);
        }
        return;
    }
    if ctx.focus {
        focus_utility(style, utility, class, theme);
        return;
    }
    if ctx.disabled {
        match utility.strip_prefix("opacity-") {
            Some(v) => style.disabled_opacity = parse_opacity(v),
            None if is_ignored(utility) => {}
            None => warn(class),
        }
        return;
    }
    if ctx.hover {
        hover_utility(style, utility, class, theme);
        return;
    }
    utility_class(style, utility, class, theme);
}

fn focus_utility(style: &mut Style, utility: &str, class: &str, theme: &Theme) {
    if utility == "ring" {
        style.focus.ring_width = Some(1.0);
    } else if let Some(width) = utility.strip_prefix("ring-") {
        if let Some(w) = parse_width(width) {
            style.focus.ring_width = Some(w);
        } else if let Some(color) = parse_color(width, theme) {
            style.focus.ring_color = Some(color);
        } else if width.starts_with("offset-") {
            // `ring-offset-*`: Rune focus rings take an offset, but shadcn uses 0.
        } else {
            warn(class);
        }
    } else if utility == "border-ring" {
        // `focus-visible:border-ring`: approximated by the ring itself in Rune.
    } else if !is_ignored(utility) {
        warn(class);
    }
}

fn hover_utility(style: &mut Style, utility: &str, class: &str, theme: &Theme) {
    if let Some(v) = utility.strip_prefix("bg-") {
        match parse_color(v, theme) {
            Some(color) => style.hover.background = Some(color),
            None => warn(class),
        }
    } else if let Some(v) = utility.strip_prefix("text-") {
        if super::is_text_size(v) {
            // `hover:text-sm` is not in the shadcn set; ignore.
        } else if let Some(color) = parse_color(v, theme) {
            style.hover.foreground = Some(color);
        } else {
            warn(class);
        }
    } else if utility == "underline" {
        style.hover.underline = true;
    } else if !is_ignored(utility) {
        warn(class);
    }
}

fn utility_class(style: &mut Style, utility: &str, class: &str, theme: &Theme) {
    // Layout.
    match utility {
        "flex" => {
            style.display = Display::Flex;
            return;
        }
        "inline-flex" => {
            style.display = Display::InlineFlex;
            return;
        }
        "block" => {
            // Block children stack, as in a bare grid.
            style.display = Display::Block;
            style.flow = Flow::Column;
            return;
        }
        "inline-block" => {
            style.display = Display::InlineBlock;
            return;
        }
        "grid" => {
            // A bare grid is one column: its children stack.
            style.display = Display::Grid;
            style.flow = Flow::Column;
            return;
        }
        "inline" => {
            style.display = Display::Inline;
            return;
        }
        "hidden" => {
            style.display = Display::Hidden;
            return;
        }
        "flex-row" => {
            style.flow = Flow::Row;
            return;
        }
        "flex-col" => {
            style.flow = Flow::Column;
            return;
        }
        "shrink" => {
            style.shrink = true;
            return;
        }
        "flex-1" | "grow" => {
            style.grow = Some(1.0);
            return;
        }
        "aspect-square" => {
            style.aspect = Some(1.0);
            return;
        }
        "aspect-video" => {
            style.aspect = Some(16.0 / 9.0);
            return;
        }
        "flex-wrap" => {
            style.wrap = true;
            return;
        }
        "border-dashed" => {
            style.border_dashed = true;
            return;
        }
        _ => {}
    }
    // `justify-items-*` and the axis-specific gaps: Rune has one uniform gap and no grid item
    // alignment, so the components lay out the parts these classes describe.
    if utility.starts_with("justify-items-")
        || utility.starts_with("justify-self-")
        || utility.starts_with("gap-x-")
        || utility.starts_with("gap-y-")
    {
        return;
    }
    if let Some(v) = utility.strip_prefix("items-") {
        match v {
            "start" => style.items = Some(Items::Start),
            "end" => style.items = Some(Items::End),
            "center" => style.items = Some(Items::Center),
            "stretch" => style.items = Some(Items::Stretch),
            _ => warn(class),
        }
        return;
    }
    if let Some(v) = utility.strip_prefix("justify-") {
        match v {
            "start" => style.justify = Some(Justify::Start),
            "end" => style.justify = Some(Justify::End),
            "center" => style.justify = Some(Justify::Center),
            "between" => style.justify = Some(Justify::Between),
            "around" => style.justify = Some(Justify::Around),
            "evenly" => style.justify = Some(Justify::Evenly),
            _ => warn(class),
        }
        return;
    }
    if let Some(v) = utility.strip_prefix("gap-") {
        match parse_space(v) {
            Some(gap) => style.gap = Some(gap),
            None => warn(class),
        }
        return;
    }

    // Sizing.
    if let Some(v) = utility.strip_prefix("min-w-") {
        style.min_width = parse_length(v, false);
        if style.min_width.is_none() {
            warn(class);
        }
        return;
    }
    if let Some(v) = utility.strip_prefix("max-w-") {
        style.max_width = container_width(v).map(Length::Px).or_else(|| parse_length(v, false));
        if style.max_width.is_none() {
            warn(class);
        }
        return;
    }
    if let Some(v) = utility.strip_prefix("min-h-") {
        style.min_height = parse_length(v, false);
        if style.min_height.is_none() {
            warn(class);
        }
        return;
    }
    if let Some(v) = utility.strip_prefix("max-h-") {
        style.max_height = parse_length(v, false);
        if style.max_height.is_none() {
            warn(class);
        }
        return;
    }
    if let Some(v) = utility.strip_prefix("size-") {
        let length = parse_length(v, true);
        style.width = length;
        style.height = length;
        if length.is_none() {
            warn(class);
        }
        return;
    }
    if let Some(v) = utility.strip_prefix("w-") {
        // `w-fit` is content width, which is the default; Rune has no fit-content track.
        if v != "fit" {
            style.width = parse_length(v, true);
            if style.width.is_none() {
                warn(class);
            }
        }
        return;
    }
    if let Some(v) = utility.strip_prefix("h-") {
        if v != "fit" {
            style.height = parse_length(v, true);
            if style.height.is_none() {
                warn(class);
            }
        }
        return;
    }

    // Spacing. `-m*` is negative margin.
    let (value, sign) = utility.strip_prefix('-').map_or((utility, 1.0), |v| (v, -1.0));
    if let Some((edge, amount)) = parse_spacing_utility(value) {
        apply_spacing(style, edge, sign * amount);
        return;
    }

    // Corners.
    if let Some(v) = utility.strip_prefix("rounded") {
        if let Some(radius) = parse_radius(v.strip_prefix('-').unwrap_or(v), theme) {
            style.radius = Some(radius);
        } else {
            warn(class);
        }
        return;
    }

    // Borders.
    if utility == "border" {
        style.border_width = Some(1.0);
        return;
    }
    if let Some(v) = utility.strip_prefix("border-") {
        if matches!(v, "x" | "y" | "t" | "r" | "b" | "l" | "s" | "e") {
            warn(class);
        } else if let Some(width) = parse_width(v) {
            style.border_width = Some(width);
        } else if let Some(color) = parse_color(v, theme) {
            style.border_color = Some(color);
        } else {
            warn(class);
        }
        return;
    }

    // Background.
    if let Some(v) = utility.strip_prefix("bg-") {
        if let Some(color) = parse_color(v, theme) {
            style.background = Some(color);
        } else {
            warn(class);
        }
        return;
    }

    // Type.
    if let Some(v) = utility.strip_prefix("font-") {
        match v {
            "thin" => style.font_weight = Some(100.0),
            "extralight" => style.font_weight = Some(200.0),
            "light" => style.font_weight = Some(300.0),
            "normal" => style.font_weight = Some(400.0),
            "medium" => style.font_weight = Some(500.0),
            "semibold" => style.font_weight = Some(600.0),
            "bold" => style.font_weight = Some(700.0),
            "extrabold" => style.font_weight = Some(800.0),
            "black" => style.font_weight = Some(900.0),
            "sans" => style.font_mono = false,
            "mono" => style.font_mono = true,
            _ => warn(class),
        }
        return;
    }
    if let Some(v) = utility.strip_prefix("text-") {
        // `text-sm/relaxed`: the size with its own line-height multiple.
        let (v, slash_leading) = match v.split_once('/') {
            Some((size, lead)) if leading_multiple(lead).is_some() => (size, leading_multiple(lead)),
            _ => (v, None),
        };
        if let Some((size, line_height)) = text_size(v) {
            style.font_size = Some(size);
            style.line_height = Some(line_height);
            if slash_leading.is_some() {
                style.leading = slash_leading;
            }
        } else if let Some(color) = parse_color(v, theme) {
            style.text_color = Some(color);
        } else if matches!(v, "left" | "start") {
            style.text_align = Some(rune::Align::Start);
        } else if matches!(v, "center") {
            style.text_align = Some(rune::Align::Center);
        } else if matches!(v, "right" | "end") {
            style.text_align = Some(rune::Align::End);
        } else if matches!(v, "justify" | "balance" | "pretty" | "wrap" | "nowrap") {
            // No Rune equivalent.
        } else if let Some(size) = parse_space(v) {
            // `text-[13px]` has no paired line height; it inherits preflight's 1.5.
            style.font_size = Some(size);
            style.line_height = Some(size * 1.5);
        } else {
            warn(class);
        }
        return;
    }

    // Line height and tracking, resolved against the font size in `text_style`.
    if let Some(multiple) = utility.strip_prefix("leading-").and_then(leading_multiple) {
        style.leading = Some(multiple);
        style.leading_px = None;
        return;
    }
    // `leading-7`: spacing units, as `h-7`.
    if let Some(units) = utility.strip_prefix("leading-").and_then(|v| v.parse::<f32>().ok()) {
        style.leading_px = Some(units * 4.0);
        style.leading = None;
        return;
    }
    if let "italic" | "not-italic" = utility {
        style.italic = utility == "italic";
        return;
    }
    if let Some(em) = match utility {
        "tracking-tighter" => Some(-0.05),
        "tracking-tight" => Some(-0.025),
        "tracking-normal" => Some(0.0),
        "tracking-wide" => Some(0.025),
        "tracking-wider" => Some(0.05),
        "tracking-widest" => Some(0.1),
        _ => None,
    } {
        style.tracking = Some(em);
        return;
    }

    // Paint.
    if utility == "shadow" {
        style.shadow = Some(ShadowKind::Sm);
        return;
    }
    if let Some(v) = utility.strip_prefix("shadow-") {
        match v {
            "xs" => style.shadow = Some(ShadowKind::Xs),
            "sm" => style.shadow = Some(ShadowKind::Sm),
            "md" => style.shadow = Some(ShadowKind::Md),
            "lg" => style.shadow = Some(ShadowKind::Lg),
            "none" => style.shadow = None,
            _ => warn(class),
        }
        return;
    }
    if let Some(v) = utility.strip_prefix("opacity-") {
        match parse_opacity(v) {
            Some(o) => style.opacity = Some(o),
            None => warn(class),
        }
        return;
    }
    if !is_ignored(utility) {
        warn(class);
    }
}

fn apply_spacing(style: &mut Style, edge: Edge, amount: f32) {
    match edge {
        Edge::All => style.padding = [Some(amount); 4],
        Edge::X => {
            style.padding[1] = Some(amount);
            style.padding[3] = Some(amount);
        }
        Edge::Y => {
            style.padding[0] = Some(amount);
            style.padding[2] = Some(amount);
        }
        Edge::Top => style.padding[0] = Some(amount),
        Edge::Right => style.padding[1] = Some(amount),
        Edge::Bottom => style.padding[2] = Some(amount),
        Edge::Left => style.padding[3] = Some(amount),
        Edge::MarginAll => style.margin = [Some(amount); 4],
        Edge::MarginX => {
            style.margin[1] = Some(amount);
            style.margin[3] = Some(amount);
        }
        Edge::MarginY => {
            style.margin[0] = Some(amount);
            style.margin[2] = Some(amount);
        }
        Edge::MarginTop => style.margin[0] = Some(amount),
        Edge::MarginRight => style.margin[1] = Some(amount),
        Edge::MarginBottom => style.margin[2] = Some(amount),
        Edge::MarginLeft => style.margin[3] = Some(amount),
    }
}

fn parse_spacing_utility(utility: &str) -> Option<(Edge, f32)> {
    let (edge, rest) = if let Some(v) = utility.strip_prefix("p-") {
        (Edge::All, v)
    } else if let Some(v) = utility.strip_prefix("px-") {
        (Edge::X, v)
    } else if let Some(v) = utility.strip_prefix("py-") {
        (Edge::Y, v)
    } else if let Some(v) = utility.strip_prefix("pt-") {
        (Edge::Top, v)
    } else if let Some(v) = utility.strip_prefix("pr-") {
        (Edge::Right, v)
    } else if let Some(v) = utility.strip_prefix("pb-") {
        (Edge::Bottom, v)
    } else if let Some(v) = utility.strip_prefix("pl-") {
        (Edge::Left, v)
    } else if let Some(v) = utility.strip_prefix("m-") {
        (Edge::MarginAll, v)
    } else if let Some(v) = utility.strip_prefix("mx-") {
        (Edge::MarginX, v)
    } else if let Some(v) = utility.strip_prefix("my-") {
        (Edge::MarginY, v)
    } else if let Some(v) = utility.strip_prefix("mt-") {
        (Edge::MarginTop, v)
    } else if let Some(v) = utility.strip_prefix("mr-") {
        (Edge::MarginRight, v)
    } else if let Some(v) = utility.strip_prefix("mb-") {
        (Edge::MarginBottom, v)
    } else {
        let v = utility.strip_prefix("ml-")?;
        (Edge::MarginLeft, v)
    };
    parse_space(rest).map(|v| (edge, v))
}

/// Tailwind's spacing scale: a number is 4 points per unit. Also `px`, `[7px]`, `[1.5rem]`.
fn parse_space(spec: &str) -> Option<f32> {
    if spec == "px" {
        return Some(1.0);
    }
    if let Some(inner) = bracket(spec) {
        return parse_css_length(inner);
    }
    spec.parse::<f32>().ok().map(|n| n * 4.0)
}

/// Tailwind's named container widths (`max-w-sm` …), in px.
fn container_width(name: &str) -> Option<f32> {
    Some(match name {
        "3xs" => 256.0,
        "2xs" => 288.0,
        "xs" => 320.0,
        "sm" => 384.0,
        "md" => 448.0,
        "lg" => 512.0,
        "xl" => 576.0,
        "2xl" => 672.0,
        "3xl" => 768.0,
        "4xl" => 896.0,
        _ => return None,
    })
}

fn parse_length(spec: &str, allow_fraction: bool) -> Option<Length> {
    match spec {
        "full" | "screen" => return Some(Length::Full),
        "px" => return Some(Length::Px(1.0)),
        "auto" => return None,
        _ => {}
    }
    if let Some(inner) = bracket(spec) {
        // `w-[60%]` is a share of the parent, like `w-3/5`.
        if let (true, Some(percent)) = (allow_fraction, inner.strip_suffix('%')) {
            return percent.parse::<f32>().ok().map(|p| Length::Fraction(p / 100.0));
        }
        return parse_css_length(inner).map(Length::Px);
    }
    if allow_fraction && let Some((a, b)) = spec.split_once('/') {
        let a = a.parse::<f32>().ok()?;
        let b = b.parse::<f32>().ok()?;
        if b != 0.0 {
            return Some(Length::Fraction(a / b));
        }
    }
    spec.parse::<f32>().ok().map(|n| Length::Px(n * 4.0))
}

fn parse_css_length(inner: &str) -> Option<f32> {
    let inner = inner.trim();
    if let Some(v) = inner.strip_suffix("px") {
        return v.parse::<f32>().ok();
    }
    if let Some(v) = inner.strip_suffix("rem").or_else(|| inner.strip_suffix("em")) {
        return v.parse::<f32>().ok().map(|n| n * 16.0);
    }
    inner.parse::<f32>().ok()
}

fn bracket(spec: &str) -> Option<&str> {
    spec.strip_prefix('[')?.strip_suffix(']')
}

pub(super) fn parse_width(spec: &str) -> Option<f32> {
    match spec {
        "0" => Some(0.0),
        "1" => Some(1.0),
        "2" => Some(2.0),
        "4" => Some(4.0),
        "8" => Some(8.0),
        _ => bracket(spec).and_then(parse_css_length),
    }
}

fn parse_opacity(spec: &str) -> Option<f32> {
    if let Some(inner) = bracket(spec) {
        return inner.parse::<f32>().ok().map(|v| v.clamp(0.0, 1.0));
    }
    spec.parse::<f32>().ok().map(|n| (n / 100.0).clamp(0.0, 1.0))
}

fn parse_radius(spec: &str, theme: &Theme) -> Option<f32> {
    Some(match spec {
        "" => 4.0,
        "none" => 0.0,
        "xs" => 2.0,
        "sm" => theme.radius_sm(),
        "md" => theme.radius_md(),
        "lg" => theme.radius_lg(),
        "xl" => theme.radius_xl(),
        "2xl" => theme.radius_2xl(),
        "3xl" => theme.radius_3xl(),
        "4xl" => theme.radius_4xl(),
        "full" => 9999.0,
        _ => return bracket(spec).and_then(parse_css_length),
    })
}

pub(crate) fn parse_color(spec: &str, theme: &Theme) -> Option<Color> {
    let (name, opacity) = match spec.rsplit_once('/') {
        Some((name, opacity)) if !opacity.is_empty() => (name, Some(opacity)),
        _ => (spec, None),
    };
    let mut color = theme.color(name).or_else(|| parse_color_name(name))?;
    if let Some(opacity) = opacity {
        // `/50` and `/50%` are the same.
        let factor = opacity.trim_end_matches('%').parse::<f32>().ok()? / 100.0;
        color = color.alpha((color.a * factor).clamp(0.0, 1.0));
    }
    Some(color)
}

/// Colours that don't need a theme: white/black, a slice of Tailwind v4's palette (exact oklch
/// values) and arbitrary hex.
fn parse_color_name(name: &str) -> Option<Color> {
    if let Some(hex) = bracket(name) {
        return rune::color::hex(hex);
    }
    Some(match name {
        "white" => Color::WHITE,
        "black" => Color::BLACK,
        "transparent" => Color::TRANSPARENT,
        "red-500" => rune::oklch(0.637, 0.237, 25.331),
        "orange-500" => rune::oklch(0.705, 0.213, 47.604),
        "amber-500" => rune::oklch(0.769, 0.188, 70.08),
        "yellow-500" => rune::oklch(0.795, 0.184, 86.047),
        "lime-500" => rune::oklch(0.768, 0.233, 130.85),
        "green-500" => rune::oklch(0.723, 0.219, 149.579),
        "emerald-500" => rune::oklch(0.696, 0.17, 162.48),
        "teal-500" => rune::oklch(0.704, 0.14, 182.503),
        "cyan-500" => rune::oklch(0.715, 0.143, 215.221),
        "sky-500" => rune::oklch(0.685, 0.169, 237.323),
        "blue-500" => rune::oklch(0.623, 0.214, 259.815),
        "indigo-500" => rune::oklch(0.585, 0.233, 277.117),
        "violet-500" => rune::oklch(0.606, 0.25, 292.717),
        "purple-500" => rune::oklch(0.627, 0.265, 303.9),
        "fuchsia-500" => rune::oklch(0.667, 0.295, 322.15),
        "pink-500" => rune::oklch(0.656, 0.241, 354.308),
        "rose-500" => rune::oklch(0.645, 0.246, 16.439),
        "gray-500" => rune::oklch(0.551, 0.027, 264.364),
        _ => return None,
    })
}

pub(super) fn text_size(name: &str) -> Option<(f32, f32)> {
    Some(match name {
        "xs" => (12.0, 16.0),
        "sm" => (14.0, 20.0),
        "base" => (16.0, 24.0),
        "lg" => (18.0, 28.0),
        "xl" => (20.0, 28.0),
        "2xl" => (24.0, 32.0),
        "3xl" => (30.0, 36.0),
        "4xl" => (36.0, 40.0),
        _ => return None,
    })
}

/// Tailwind's named line heights, as multiples of the font size.
fn leading_multiple(name: &str) -> Option<f32> {
    Some(match name {
        "none" => 1.0,
        "tight" => 1.25,
        "snug" => 1.375,
        "normal" => 1.5,
        "relaxed" => 1.625,
        "loose" => 2.0,
        _ => return None,
    })
}

/// Classes the subset parses but does not paint: Tailwind resets, transitions, text decoration on
/// hover, and the layout/animation work the components do themselves (clipping, pulses, grid
/// placement).
fn is_ignored(utility: &str) -> bool {
    // Group and peer markers only name an element for `group-*:` / `peer-*:` selectors.
    utility == "group"
        || utility.starts_with("group/")
        || utility.starts_with("peer/")
        || utility == "touch-none"
        // `align-middle` on a table cell: the cell is a flex box that centres its content.
        || utility.starts_with("align-")
        || utility.starts_with("cursor-")
        || utility.starts_with("scroll-p")
        || utility.starts_with("scroll-m")
        || utility == "outline-none"
        || utility == "whitespace-nowrap"
        || utility == "shrink-0"
        || utility == "pointer-events-none"
        || utility == "select-none"
        || utility == "truncate"
        || utility == "relative"
        // Placed by the component in code (`El::absolute`), as its class string in the TSX is.
        || utility == "absolute"
        || utility == "animate-pulse"
        || utility == "animate-spin"
        || utility == "field-sizing-content"
        || utility == "break-words"
        || utility == "caption-bottom"
        || utility == "sr-only"
        || utility.starts_with("line-clamp-")
        || utility.starts_with("basis-")
        || utility == "peer"
        || utility == "@container/card-header"
        || utility == "self-start"
        || utility == "self-end"
        || utility.starts_with("transition")
        || utility.starts_with("duration-")
        || utility.starts_with("ease-")
        || utility.starts_with("delay-")
        || utility.starts_with("underline-offset-")
        || utility.starts_with("grid-cols-")
        || utility.starts_with("grid-rows-")
        || utility.starts_with("auto-rows-")
        || utility.starts_with("col-start-")
        || utility.starts_with("col-span-")
        || utility.starts_with("row-start-")
        || utility.starts_with("row-span-")
        || utility.starts_with("justify-self-")
        || utility.starts_with("gap-x-")
        || utility.starts_with("gap-y-")
        || utility == "outline-hidden"
        || utility.starts_with("overflow-")
        || utility.starts_with("z-")
        // Text wrapping, scroll edges and the running title's sweep: the component's own calls.
        || utility == "wrap-break-word"
        || utility == "tabular-nums"
        || utility == "shimmer"
        || utility.starts_with("scroll-fade")
        || utility.starts_with("scrollbar-")
        || utility.starts_with("snap-")
        || utility.starts_with("overscroll-")
}

/// Split `hover:dark:bg-x` on top-level `:`, leaving bracket interiors (`[&_svg:not(...)]`)
/// alone.
pub(super) fn split_variants(class: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, ch) in class.char_indices() {
        match ch {
            '[' => depth += 1,
            ']' => depth -= 1,
            ':' if depth == 0 => {
                parts.push(&class[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&class[start..]);
    parts
}

/// Debug builds report an unsupported class once per run, so a new one stands out.
fn warn(class: &str) {
    #[cfg(debug_assertions)]
    {
        thread_local!(static SEEN: std::cell::RefCell<std::collections::HashSet<String>> = Default::default());
        if SEEN.with(|seen| seen.borrow_mut().insert(class.to_string())) {
            eprintln!("shadcn-ui-rs tw: ignoring unsupported class `{class}`");
        }
    }
    #[cfg(not(debug_assertions))]
    let _ = class;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_variants_keeps_bracket_colons() {
        assert_eq!(split_variants("hover:bg-primary/90"), ["hover", "bg-primary/90"]);
        assert_eq!(split_variants("bg-primary"), ["bg-primary"]);
        assert_eq!(split_variants("[&_svg:not([class*='size-'])]:size-4"), ["[&_svg:not([class*='size-'])]", "size-4"]);
    }

    #[test]
    fn ignored_classes_are_known() {
        assert!(is_ignored("transition-all"));
        assert!(is_ignored("underline-offset-4"));
        assert!(is_ignored("overflow-hidden"));
        assert!(is_ignored("grid-cols-[0_1fr]"));
        assert!(is_ignored("col-start-2"));
        assert!(is_ignored("gap-y-0.5"));
        assert!(!is_ignored("bg-primary"));
    }

    #[test]
    fn display_selectors_are_dropped() {
        let classes = "[a&]:hover:bg-primary/90 data-[size=lg]:size-10 group-data-[size=sm]/avatar:text-xs *:data-[slot=alert-description]:text-destructive/90";
        let s = Style::parse(classes, &Theme::light());
        assert_eq!(s.background, None);
        assert_eq!(s.width, None);
        assert_eq!(s.font_size, None);
        assert_eq!(s.text_color, None);
    }

    #[test]
    fn fit_width_is_content_width() {
        let s = Style::parse("w-fit bg-accent", &Theme::light());
        assert_eq!(s.width, None);
        assert_eq!(s.background, Some(Theme::light().colors.accent));
    }

    #[test]
    fn leading_none_and_tracking_tight_resolve_against_the_font_size() {
        let s = Style::parse("leading-none font-semibold text-sm tracking-tight", &Theme::light());
        let t = s.text_style();
        assert_eq!((t.size, t.line_height, t.weight), (14.0, 14.0, 600.0));
        assert!((t.tracking - (-0.025 * 14.0)).abs() < 1e-6);
    }

    #[test]
    fn leading_in_units_and_italic() {
        let t = Style::parse("leading-7 text-xl italic", &Theme::light()).text_style();
        assert_eq!((t.size, t.line_height, t.italic), (20.0, 28.0, true));
        // The last leading wins, whichever way it is written.
        assert_eq!(Style::parse("leading-7 leading-none text-xl", &Theme::light()).text_style().line_height, 20.0);
        assert!(!Style::parse("italic not-italic", &Theme::light()).text_style().italic);
    }

    #[test]
    fn tracking_shadow_lg_and_rounded_xs() {
        let t = Theme::light();
        // The last tracking class wins, whatever it is.
        let s = Style::parse(&super::super::merge_classes(["tracking-tight", "tracking-widest"]), &t);
        assert_eq!(s.tracking, Some(0.1));
        assert_eq!(Style::parse("shadow-lg", &t).shadow, Some(ShadowKind::Lg));
        assert_eq!(Style::parse("shadow", &t).shadow, Some(ShadowKind::Sm));
        assert_eq!(Style::parse("rounded-xs", &t).radius, Some(2.0));
    }
}
