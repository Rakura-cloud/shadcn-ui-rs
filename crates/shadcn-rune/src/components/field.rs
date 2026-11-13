//! shadcn/ui `Field`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/field.tsx`.
//!
//! `responsive` orientation switches at a 448 px container; Rune has no container queries, so it
//! is laid out as `vertical` (use `horizontal` where the container is wide). `data-[invalid=true]:
//! text-destructive` is inherited text colour in CSS; pass `text-destructive` to the label and
//! description instead. The description's `nth-last-2:-mt-1` tightening is left out.

use rune::{El, col, row, text};

use super::label::Label;
use super::part::part;
use crate::theme::Theme;
use crate::tw::Style;

part!(
    /// `variant="legend"`; for `variant="label"` use [`field_legend_label`].
    text FieldLegend,
    "mb-3 font-medium text-base"
);
part!(box FieldGroup, "flex w-full flex-col gap-7");
part!(box FieldContent, "flex flex-1 flex-col gap-1.5 leading-snug");
part!(text FieldTitle, "flex w-fit items-center gap-2 text-sm leading-snug font-medium");
part!(text FieldDescription, "text-sm leading-normal font-normal text-muted-foreground");
part!(text FieldError, "text-sm font-normal text-destructive");

const FIELD_SET_CLASSES: &str = "flex flex-col gap-6";

/// A `<fieldset>`: its `gap-6` runs between the fields, not around the legend, which a browser
/// lays out on the border, so [`FieldSet::legend`] (and the description that follows it, which
/// the TSX pulls up with `[[data-variant=legend]+&]:-mt-1.5`) sit above the gapped fields.
pub struct FieldSet {
    class: String,
    legend: Option<El>,
    description: Option<El>,
    children: Vec<El>,
}

impl FieldSet {
    pub const CLASSES: &'static str = FIELD_SET_CLASSES;

    pub fn new() -> FieldSet {
        FieldSet { class: String::new(), legend: None, description: None, children: Vec::new() }
    }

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

    pub fn legend(mut self, legend: El) -> Self {
        self.legend = Some(legend);
        self
    }

    pub fn description(mut self, description: El) -> Self {
        self.description = Some(description);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn style(&self, theme: &Theme) -> Style {
        Style::parse(&crate::tw::merge_classes([FIELD_SET_CLASSES, &self.class]), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.style(theme);
        let mut body = style.apply(col(), theme);
        for child in self.children {
            body = body.child(child);
        }
        if self.legend.is_none() && self.description.is_none() {
            return body;
        }
        let has_legend = self.legend.is_some();
        let mut head = col().w_full();
        if let Some(legend) = self.legend {
            head = head.child(legend);
        }
        if let Some(description) = self.description {
            head = head.child(if has_legend { description.mt(-6.0) } else { description });
        }
        col().w_full().gap(style.gap.unwrap_or(24.0)).child(head).child(body)
    }
}

impl Default for FieldSet {
    fn default() -> Self {
        Self::new()
    }
}

/// `<FieldLegend variant="label">`.
pub fn field_legend_label(label: impl Into<String>) -> FieldLegend {
    FieldLegend::new(label).class("text-sm")
}

/// `FieldLabel`: a [`Label`] with `flex w-fit gap-2 leading-snug`.
pub fn field_label(label: impl Into<String>) -> Label {
    Label::new(label).class("w-fit gap-2 leading-snug")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Vertical,
    Horizontal,
    Responsive,
}

impl Orientation {
    pub const ALL: [Orientation; 3] = [Orientation::Vertical, Orientation::Horizontal, Orientation::Responsive];

    pub const fn classes(self) -> &'static str {
        match self {
            Orientation::Vertical | Orientation::Responsive => "flex-col items-stretch",
            Orientation::Horizontal => "flex-row items-center",
        }
    }
}

const FIELD_BASE: &str = "group/field flex w-full gap-3";

pub struct Field {
    orientation: Orientation,
    class: String,
    children: Vec<El>,
}

impl Field {
    pub fn new() -> Field {
        Field { orientation: Orientation::Vertical, class: String::new(), children: Vec::new() }
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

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

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let classes = crate::tw::merge_classes([FIELD_BASE, self.orientation.classes(), &self.class]);
        let style = Style::parse(&classes, theme);
        let mut el = style.apply(if style.flow == crate::tw::Flow::Column { col() } else { row() }, theme).role("group");
        for child in self.children {
            el = el.child(child);
        }
        el
    }
}

impl Default for Field {
    fn default() -> Self {
        Self::new()
    }
}

/// `FieldSeparator`: a rule, with `label` centred over it on the page background.
pub fn field_separator(theme: &Theme, label: Option<&str>) -> El {
    let line = || rune::el().h(1.0).fill(theme.colors.border);
    let body = match label {
        None => col().w_full().h(20.0).justify_center().child(line().w_full()),
        Some(label) => row().w_full().h(20.0).items_center().child(line().grow(1.0)).child(
            row().px(8.0).child(
                text(label).font(rune::TextStyle::new(14.0, 400.0).lh(20.0)).color(theme.colors.muted_foreground).single_line(),
            ),
        ).child(line().grow(1.0)),
    };
    body.mt(-8.0).mb(-8.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metrics_match_shadcn() {
        let theme = Theme::light();
        assert_eq!(FieldSet::new().style(&theme).gap, Some(24.0));
        assert_eq!(FieldGroup::new().style(&theme).gap, Some(28.0));
        let legend = FieldLegend::new("x").style(&theme).text_style();
        assert_eq!((legend.size, legend.weight), (16.0, 500.0));
        assert_eq!(field_legend_label("x").style(&theme).text_style().size, 14.0);
    }

    #[test]
    fn builds_fields() {
        for theme in [Theme::light(), Theme::dark()] {
            for orientation in Orientation::ALL {
                let _ = Field::new().orientation(orientation).child(field_label("Name").build(&theme)).build(&theme);
            }
            let _ = field_separator(&theme, Some("Or"));
            let _ = field_separator(&theme, None);
        }
    }
}
