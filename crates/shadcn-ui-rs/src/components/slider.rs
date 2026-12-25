//! shadcn/ui `Slider` (horizontal, single value).

use rune::{Drag, El, Tx, el, row};

use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

pub const ROOT_CLASSES: &str = "relative flex w-full touch-none items-center select-none data-[disabled]:opacity-50";
pub const TRACK_CLASSES: &str = "relative grow overflow-hidden rounded-full bg-muted h-1.5 w-full";
pub const RANGE_CLASSES: &str = "absolute bg-primary h-full";
/// The thumb's TSX classes less `transition-[color,box-shadow]`, the focus ring and `hover:ring-4` (the halo below).
pub const THUMB_CLASSES: &str = "block size-4 shrink-0 rounded-full border border-primary bg-white shadow-sm";

/// A handler attached at build time, given the `(min, max, step, value)` the builder ended with.
type Act = Box<dyn FnOnce(El, (f32, f32, f32, f32)) -> El>;

pub fn snap_value(raw: f32, min: f32, max: f32, step: f32) -> f32 {
    // `f32::clamp` panics when min > max; a `min(150)` with the default `max(100)` is an empty range.
    let max = max.max(min);
    let clamped = raw.clamp(min, max);
    if step <= 0.0 {
        return clamped;
    }
    let steps = ((clamped - min) / step).round();
    // Rounded to the step's (or the minimum's) decimals, as Radix does: three steps of 0.1 are 0.3, not 0.30000001.
    let decimals = |x: f32| x.to_string().split_once('.').map_or(0, |(_, d)| d.len());
    let places = decimals(step).max(decimals(min));
    let value = f64::from(min) + f64::from(steps) * f64::from(step);
    // Adding zero drops the sign of a `-0.0`, which would print as "-0".
    format!("{value:.places$}").parse().unwrap_or(clamped).clamp(min, max) + 0.0
}

pub fn value_from_pointer(x: f32, width: f32, min: f32, max: f32, step: f32) -> f32 {
    if width <= 0.0 {
        return min;
    }
    let t = (x / width).clamp(0.0, 1.0);
    let raw = min + t * (max - min);
    snap_value(raw, min, max, step)
}

pub struct Slider {
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    disabled: bool,
    aria_label: Option<String>,
    class: String,
    acts: Vec<Act>,
}

impl Slider {
    pub fn new() -> Self {
        Slider { value: 0.0, min: 0.0, max: 100.0, step: 1.0, disabled: false, aria_label: None, class: String::new(), acts: Vec::new() }
    }

    /// The accessible name, for a screen reader: the text of a `Label` beside it is not linked to
    /// it, so name the control here.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        let f = std::rc::Rc::new(f);
        self.acts.push(Box::new(move |el, (min, max, step, value)| {
            let (drag, keys, ends) = (f.clone(), f.clone(), f);
            // Arrows move one step and Page Up/Down ten (Radix does the same); Home and End go to the ends.
            el.on_drag(move |s: &mut S, d: &mut Drag, _tx: &mut Tx| {
                drag(s, value_from_pointer(d.x, d.w, min, max, step));
            })
            .on_step(move |s: &mut S, delta, _tx: &mut Tx| keys(s, snap_value(value + delta as f32 * step, min, max, step)))
            .on_step_limit(move |s: &mut S, to_max, _tx: &mut Tx| ends(s, if to_max { max } else { min }))
        }));
        self
    }

    pub fn classes(&self) -> String {
        merge_classes([ROOT_CLASSES, &self.class])
    }

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        Style::parse(&self.classes(), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let fraction = if self.max > self.min {
            ((self.value.clamp(self.min, self.max) - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let track_style = Style::parse(TRACK_CLASSES, theme);
        let range_color = Style::parse(RANGE_CLASSES, theme).background.unwrap_or(theme.colors.primary);
        let track_color = track_style.background.unwrap_or(theme.colors.muted);
        let radius = track_style.radius.unwrap_or(9999.0);

        let range = el().h_full().w_frac(fraction).fill(range_color);
        let track = el().w_full().h_full().clip_rounded(radius).fill(track_color).child(range);

        // Radix moves the range and the thumb with the value, in the frame: nothing in the TSX transitions them.
        let mut root = el()
            .key("slider")
            .role("slider")
            .range_value(self.value.into(), self.min.into(), self.max.into())
            .range_step(self.step.into())
            .motion(rune::Spring::NONE);
        if let Some(label) = &self.aria_label {
            root = root.label(label.clone());
        }
        root = style.apply(root, theme);
        // shadcn's root is the 6pt track; the 16pt thumb overflows it. Keep 16pt for the hit area
        // and pull the neighbours back in with negative margins.
        root = root.h(16.0).mt(-5.0).mb(-5.0).items_center();
        if self.disabled {
            root = root.disabled(true).layer_opacity(style.disabled_opacity.unwrap_or(0.5));
        } else {
            root = root.focusable(true);
        }
        root = root.child(el().w_full().h(6.0).items_center().child(track));
        // The thumb sits over the track: a spacer of `fraction` of the width, then the thumb pulled
        // back by `fraction` of its own width so it stays inside the track ends, as Radix keeps it.
        // `hover:ring-4 ring-ring/50`: a 4pt halo that fades in with the hover, 150 ms.
        let halo = el().absolute(-4.0, -4.0).size(24.0, 24.0).radius(12.0).fill(theme.colors.ring.alpha(0.5)).group_opacity(0.0, 1.0);
        let knob = Style::parse(THUMB_CLASSES, theme).apply(el(), theme);
        let thumb = crate::motion::hover_transition(
            el().key("slider-thumb").size(16.0, 16.0).ml(-16.0 * fraction).hover_group().child(halo).child(knob),
        );
        root = root.child(row().w_full().h(16.0).items_center().child(el().w_frac(fraction).h(16.0)).child(thumb).absolute(0.0, 0.0));

        // A disabled control takes no handlers: Rune's `disabled` leaves drag handling on.
        if !self.disabled {
            for act in self.acts {
                root = act(root, (self.min, self.max, self.step, self.value));
            }
        }
        root
    }
}

impl Default for Slider {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_value_basic() {
        assert_eq!(snap_value(0.0, 0.0, 100.0, 10.0), 0.0);
        assert_eq!(snap_value(25.0, 0.0, 100.0, 10.0), 30.0);
        assert_eq!(snap_value(100.0, 0.0, 100.0, 10.0), 100.0);
    }

    #[test]
    fn small_steps_leave_no_float_noise() {
        assert_eq!(snap_value(0.300_000_07, -1.0, 1.0, 0.1), 0.3);
        assert_eq!(snap_value(1.26, 0.25, 5.0, 0.5), 1.25);
        assert_eq!(snap_value(7.0, 0.0, 9.0, 1.0), 7.0);
        assert_eq!(snap_value(0.0, -0.3, 1.0, 0.1).to_string(), "0");
    }

    #[test]
    fn an_empty_range_does_not_panic() {
        assert_eq!(snap_value(120.0, 150.0, 100.0, 1.0), 150.0);
        assert_eq!(value_from_pointer(50.0, 100.0, 150.0, 100.0, 1.0), 150.0);
    }

    #[test]
    fn value_from_pointer_clamps() {
        assert_eq!(value_from_pointer(-10.0, 100.0, 0.0, 100.0, 1.0), 0.0);
        assert_eq!(value_from_pointer(200.0, 100.0, 0.0, 100.0, 1.0), 100.0);
        assert_eq!(value_from_pointer(50.0, 100.0, 0.0, 100.0, 10.0), 50.0);
    }

    #[test]
    fn builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            let _ = Slider::new().value(50.0).build(&theme);
            let _ = Slider::new().disabled(true).build(&theme);
        }
    }
}
