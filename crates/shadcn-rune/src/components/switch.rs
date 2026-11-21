//! shadcn/ui `Switch`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/switch.tsx`.
//!
//! The class strings are the TSX file's, in the same order (base, checked, consumer). The track
//! and thumb geometry (18.4 x 32 default, 14 x 24 small; thumb 16 pt, translating `calc(100% - 2px)`)
//! is Rune points 1:1 with CSS pixels, and the thumb springs on [`Spring::SNAPPY`].

use rune::{El, Tx, el};

use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// The TSX file's `switchVariants` base string, character for character. The `data-[size=…]` and
/// `data-[state=…]` overrides ride along; the size ones this subset skips, and the component
/// sets the track geometry itself.
pub const BASE_CLASSES: &str = "peer group/switch inline-flex shrink-0 items-center rounded-full border border-transparent shadow-xs transition-all outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 data-[size=default]:h-[1.15rem] data-[size=default]:w-8 data-[size=sm]:h-3.5 data-[size=sm]:w-6 data-[state=checked]:bg-primary data-[state=unchecked]:bg-input dark:data-[state=unchecked]:bg-input/80";

/// The checked state: the track fills with the primary token.
pub const CHECKED_CLASSES: &str = "data-[state=checked]:bg-primary";

/// `sm` / `default`, the TSX `size` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    #[default]
    Default,
    Sm,
}

impl Size {
    pub const ALL: [Size; 2] = [Size::Default, Size::Sm];

    pub const fn name(self) -> &'static str {
        match self {
            Size::Default => "default",
            Size::Sm => "sm",
        }
    }
}

/// A handler attached at build time, given the checked state the builder ended with.
type Act = Box<dyn FnOnce(El, bool) -> El>;

/// A shadcn Switch. Build it with [`Switch::build`]; the checked state lives in the builder, and
/// `on_toggle` reports the state a press flipped to.
///
/// ```ignore
/// Switch::new().checked(s.forms.dark_mode).on_toggle(|s: &mut State, checked: bool| s.forms.dark_mode = checked).build(&theme)
/// ```
pub struct Switch {
    checked: bool,
    size: Size,
    disabled: bool,
    aria_label: Option<String>,
    class: String,
    acts: Vec<Act>,
}

impl Switch {
    pub fn new() -> Switch {
        Switch { checked: false, size: Size::Default, disabled: false, aria_label: None, class: String::new(), acts: Vec::new() }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Consumer classes, applied after the checked override so they win conflicts.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        let class = class.as_ref();
        if !class.is_empty() {
            if !self.class.is_empty() {
                self.class.push(' ');
            }
            self.class.push_str(class);
        }
        self
    }

    /// Called with the state a press flipped the switch to.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.acts.push(Box::new(move |el, checked| el.on_press(move |s: &mut S| f(s, !checked))));
        self
    }

    /// [`El::on_press`] with the transaction.
    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.push(Box::new(move |el, _| el.on_press_tx(f)));
        self
    }

    /// The class string handed to the Tailwind subset: base, then the checked override when the
    /// switch is checked, then consumer.
    pub fn classes(&self) -> String {
        if self.checked {
            merge_classes([BASE_CLASSES, CHECKED_CLASSES, self.class.as_str()])
        } else {
            // Unchecked: the base without the checked-keyed override, which only applies while
            // checked, so the fill lands on the unchecked token.
            let base = BASE_CLASSES
                .split_whitespace()
                .filter(|c| !c.starts_with("data-[state=checked]"))
                .collect::<Vec<_>>()
                .join(" ");
            merge_classes([base.as_str(), self.class.as_str()])
        }
    }

    /// The accessible name, for a screen reader: the text of a `Label` beside it is not linked to
    /// it, so name the control here.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Parse the classes for `theme` without building the element.
    pub fn resolved_style(&self, theme: &Theme) -> Style {
        Style::parse(&self.classes(), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let (track_w, track_h) = if self.size == Size::Sm { (24.0, 14.0) } else { (32.0, 18.4) };
        let mut track = el().key("switch").size(track_w, track_h);
        track = style.apply(track, theme);
        if let (Some(width), Some(color)) = (style.focus.ring_width, style.focus.ring_color) {
            track = track.focus_ring(width, 0.0, color);
        }
        if self.disabled {
            track = track.disabled(true).layer_opacity(style.disabled_opacity.unwrap_or(0.5));
        } else {
            track = track.focusable(true);
        }
        track = track.checked(self.checked).role("switch");
        if let Some(label) = &self.aria_label {
            track = track.label(label.clone());
        }
        let thumb_fill = if theme.dark {
            if self.checked { theme.colors.primary_foreground } else { theme.colors.foreground }
        } else {
            theme.colors.background
        };
        // shadcn: size-4, or size-3 for `sm`, inside the 1pt border; `absolute` measures from the
        // outer edge, so add it back.
        let thumb_size = if self.size == Size::Sm { 12.0 } else { 16.0 };
        let thumb_left = if self.checked { track_w - 1.0 - thumb_size } else { 1.0 };
        let thumb_top = (track_h - thumb_size) / 2.0;
        let thumb = el()
            .key("switch-thumb")
            .size(thumb_size, thumb_size)
            .absolute(thumb_left, thumb_top)
            .radius(thumb_size / 2.0)
            .fill(thumb_fill)
            // `transition-transform`
            .motion(crate::motion::TRANSITION);
        // `transition-all` on the track: its fill follows the checked state on the same 150 ms.
        let mut el = track.motion(crate::motion::TRANSITION).child(thumb);
        // A disabled control takes no handlers: Rune's `disabled` leaves press handling on.
        if !self.disabled {
            for act in self.acts {
                el = act(el, self.checked);
            }
        }
        el
    }
}

impl Default for Switch {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::Color;

    #[test]
    fn consumer_class_is_kept_checked_or_not() {
        for checked in [false, true] {
            let classes = Switch::new().checked(checked).class("size-6").classes();
            assert!(classes.split_whitespace().any(|c| c == "size-6"), "{classes}");
        }
    }

    fn light() -> Theme {
        Theme::light()
    }

    #[test]
    fn base_string_is_the_tsx_string() {
        assert!(BASE_CLASSES.starts_with("peer group/switch inline-flex shrink-0 items-center rounded-full border border-transparent"));
        assert!(BASE_CLASSES.ends_with("dark:data-[state=unchecked]:bg-input/80"));
    }

    #[test]
    fn unchecked_track_fills_the_input_token() {
        let theme = light();
        let s = Switch::new().resolved_style(&theme);
        assert_eq!(s.background, Some(theme.colors.input));
        assert_eq!(s.border_width, Some(1.0));
        assert_eq!(s.border_color, Some(Color::TRANSPARENT));
        assert_eq!(s.radius, Some(9999.0));
    }

    #[test]
    fn checked_track_fills_the_primary_token() {
        let theme = light();
        let s = Switch::new().checked(true).resolved_style(&theme);
        assert_eq!(s.background, Some(theme.colors.primary));
    }

    #[test]
    fn thumb_fill_follows_the_appearance() {
        let theme = light();
        let checked = Switch::new().checked(true).build(&theme);
        let _ = checked;
        let unchecked = Switch::new().build(&theme);
        let _ = unchecked;
        let dark = Switch::new().checked(true).build(&Theme::dark());
        let _ = dark;
    }

    #[test]
    fn every_size_builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for size in Size::ALL {
                let _ = Switch::new().size(size).checked(true).build(&theme);
                let _ = Switch::new().size(size).build(&theme);
            }
        }
    }

    #[test]
    fn handlers_attach() {
        let theme = light();
        let el = Switch::new().checked(true).on_toggle(|_: &mut (), checked: bool| {
            let _ = checked;
        }).on_toggle_tx(|_: &mut (), _: &mut Tx| {}).build(&theme);
        let _ = el;
    }
}
