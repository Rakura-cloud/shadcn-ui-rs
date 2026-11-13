//! A styled box or text leaf: shadcn's many `<div className={cn(BASE, className)}>` parts.
//!
//! [`part!`] stamps out one struct per part with the usual `class` / `child` / `build` surface, so
//! a part is its TSX class string and nothing else. Rune has no CSS inheritance: a part whose
//! text colour or size comes from its parent in the TSX carries those classes itself.

use rune::{El, col, row, text};

use crate::theme::Theme;
use crate::tw::{Flow, Style, merge_classes};

/// What every [`part!`] wraps.
pub struct Part {
    base: &'static str,
    class: String,
    label: Option<String>,
    single_line: bool,
    children: Vec<El>,
}

impl Part {
    pub fn new(base: &'static str, single_line: bool) -> Part {
        Part { base, class: String::new(), label: None, single_line, children: Vec::new() }
    }

    pub fn label(mut self, label: impl Into<String>) -> Part {
        self.label = Some(label.into());
        self
    }

    /// Consumer classes, applied after the base so they win conflicts.
    pub fn class(mut self, class: impl AsRef<str>) -> Part {
        let class = class.as_ref();
        if !class.is_empty() {
            if !self.class.is_empty() {
                self.class.push(' ');
            }
            self.class.push_str(class);
        }
        self
    }

    pub fn child(mut self, child: El) -> Part {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Part {
        self.children.extend(children);
        self
    }

    /// The parsed classes: base, then consumer.
    pub fn style(&self, theme: &Theme) -> Style {
        Style::parse(&merge_classes([self.base, &self.class]), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        self.build_with(theme, "")
    }

    /// [`Part::build`] with `extra` classes after the consumer's: what a parent's inherited
    /// styles (a footer's `font-medium`) add.
    pub fn build_with(self, theme: &Theme, extra: &str) -> El {
        let style = Style::parse(&merge_classes([self.base, &self.class, extra]), theme);
        let mut el = if style.flow == Flow::Column { col() } else { row() };
        el = style.apply(el, theme);
        if let Some(label) = self.label {
            let mut leaf = text(label).font(style.text_style()).color(style.resolved_text_color(theme));
            // A wrapping leaf fills its box so it breaks at the box edge instead of overflowing it.
            leaf = if self.single_line { leaf.single_line() } else { leaf.wrap().w_full() };
            if let Some(align) = style.text_align {
                leaf = leaf.align(align);
                // In a row the leaf is only as wide as its text, so the box places it instead.
                if style.flow == Flow::Row && style.justify.is_none() {
                    el = match align {
                        rune::Align::Start => el,
                        rune::Align::Center => el.justify_center(),
                        rune::Align::End => el.justify_end(),
                    };
                }
            }
            el = el.child(leaf);
        }
        for child in self.children {
            el = el.child(child);
        }
        el
    }
}

/// `part!(box Name, CLASSES)`: a container. `part!(text Name, CLASSES)`: a wrapping text leaf,
/// `Name::new(label)`. `part!(line Name, CLASSES)`: the same on one line (`whitespace-nowrap`).
macro_rules! part {
    ($(#[$doc:meta])* box $name:ident, $base:expr) => {
        $(#[$doc])*
        pub struct $name($crate::components::part::Part);
        impl $name {
            pub const CLASSES: &'static str = $base;
            pub fn new() -> Self {
                Self($crate::components::part::Part::new($base, false))
            }
            part!(@methods);
        }
        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
    ($(#[$doc:meta])* text $name:ident, $base:expr) => {
        part!(@leaf $(#[$doc])* $name, $base, false);
    };
    ($(#[$doc:meta])* line $name:ident, $base:expr) => {
        part!(@leaf $(#[$doc])* $name, $base, true);
    };
    (@leaf $(#[$doc:meta])* $name:ident, $base:expr, $line:expr) => {
        $(#[$doc])*
        pub struct $name($crate::components::part::Part);
        impl $name {
            pub const CLASSES: &'static str = $base;
            pub fn new(label: impl Into<String>) -> Self {
                Self($crate::components::part::Part::new($base, $line).label(label))
            }
            part!(@methods);
        }
    };
    (@methods) => {
        pub fn class(self, class: impl AsRef<str>) -> Self {
            Self(self.0.class(class))
        }
        pub fn child(self, child: rune::El) -> Self {
            Self(self.0.child(child))
        }
        pub fn children(self, children: impl IntoIterator<Item = rune::El>) -> Self {
            Self(self.0.children(children))
        }
        pub fn style(&self, theme: &$crate::theme::Theme) -> $crate::tw::Style {
            self.0.style(theme)
        }
        pub fn build(self, theme: &$crate::theme::Theme) -> rune::El {
            self.0.build(theme)
        }
    };
}
pub(crate) use part;
