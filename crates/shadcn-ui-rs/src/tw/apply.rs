//! Painting a parsed [`Style`] onto a Rune element.

use rune::{Color, El};

use crate::theme::Theme;

use super::{Display, Items, Justify, Length, Style};

impl Style {
    /// Apply layout, paint and typography to `el`. Text children still need
    /// [`Style::text_style`] and [`Style::resolved_text_color`].
    ///
    /// The padding it sets includes the border width (Rune's border draws inside the padding box,
    /// CSS's outside it), so padding you set afterwards, e.g. from [`Style::has_svg_padding`],
    /// must add `border_width` itself.
    pub fn apply(&self, mut el: El, theme: &Theme) -> El {
        if let Some(w) = self.width {
            el = set_width(el, w);
        }
        if let Some(h) = self.height {
            el = set_height(el, h);
        }
        if let Some(w) = self.min_width {
            el = set_min_width(el, w);
        }
        if let Some(w) = self.max_width {
            el = set_max_width(el, w);
        }
        if let Some(h) = self.min_height {
            el = set_min_height(el, h);
        }
        if let Some(h) = self.max_height {
            el = set_max_height(el, h);
        }
        if let Some(ratio) = self.aspect {
            el = el.aspect_ratio(ratio);
        }
        if self.shrink {
            el = el.shrink();
        }
        if let Some(grow) = self.grow {
            el = el.grow(grow);
        }
        if self.wrap {
            el = el.flex_wrap();
        }
        if let Some(gap) = self.gap {
            el = el.gap(gap);
        }
        match self.items {
            Some(Items::Start) => el = el.items_start(),
            Some(Items::End) => el = el.items_end(),
            Some(Items::Center) => el = el.items_center(),
            Some(Items::Stretch) => el = el.items_stretch(),
            None => {}
        }
        match self.justify {
            Some(Justify::Start) => el = el.justify_start(),
            Some(Justify::End) => el = el.justify_end(),
            Some(Justify::Center) => el = el.justify_center(),
            Some(Justify::Between) => el = el.justify_between(),
            Some(Justify::Around) => el = el.justify_around(),
            Some(Justify::Evenly) => el = el.justify_evenly(),
            None => {}
        }
        // A CSS border takes layout space; Rune's draws inside the box, so pad by its width.
        let border = self.border_width.filter(|w| *w > 0.0).unwrap_or(0.0);
        let pad = |v: Option<f32>| if border > 0.0 { Some(v.unwrap_or(0.0) + border) } else { v };
        let [top, right, bottom, left] = self.padding.map(pad);
        if let Some(v) = top {
            el = el.pt(v);
        }
        if let Some(v) = right {
            el = el.pr(v);
        }
        if let Some(v) = bottom {
            el = el.pb(v);
        }
        if let Some(v) = left {
            el = el.pl(v);
        }
        let [top, right, bottom, left] = self.margin;
        if let Some(v) = top {
            el = el.mt(v);
        }
        if let Some(v) = right {
            el = el.mr(v);
        }
        if let Some(v) = bottom {
            el = el.mb(v);
        }
        if let Some(v) = left {
            el = el.ml(v);
        }
        if let Some(radius) = self.radius {
            el = el.radius(radius);
        }
        if let Some(width) = self.border_width.filter(|w| *w > 0.0) {
            el = el.border(width, self.border_color.unwrap_or(theme.colors.border));
            if self.border_dashed {
                // Chrome's dashed border: dashes and gaps three widths long.
                el = el.border_dash(3.0 * width, 3.0 * width);
            }
        }
        // Rune paints a box-shadow under the whole box where CSS clips it out, so a shadowed box
        // with a missing or translucent fill would show the shadow as a grey tint. Composite the
        // fill over the page background instead (what CSS shows through a transparent box).
        // shortcut: assumes the page background is behind it, not a card; pass a backdrop if that matters.
        let fill = match (self.background, self.shadow.is_some()) {
            (Some(color), true) if color.a < 1.0 => Some(over(color, theme.colors.background)),
            (None, true) => Some(theme.colors.background),
            (color, _) => color,
        };
        if let Some(color) = fill {
            el = el.fill(color);
        }
        if let Some(shadow) = self.shadow {
            for layer in shadow.shadows() {
                el = el.box_shadow(layer);
            }
        }
        if let Some(opacity) = self.opacity {
            el = el.layer_opacity(opacity);
        }
        if self.display == Display::Hidden {
            // Rune has no display:none; zero opacity keeps the box in flow, which is the closest
            // non-destructive approximation for a gallery.
            el = el.layer_opacity(0.0);
        }
        el
    }
}

/// Source-over of straight-alpha colours in the window's blend space, as CSS composites a
/// translucent background over the page.
pub(crate) fn over(top: Color, bottom: Color) -> Color {
    let a = top.a + bottom.a * (1.0 - top.a);
    if a <= 0.0 {
        return Color::TRANSPARENT;
    }
    type Curve = fn(f32) -> f32;
    let (enc, dec): (Curve, Curve) =
        if rune::theme::blends_srgb() { (rune::theme::srgb_encode, rune::theme::srgb_decode) } else { (|c| c, |c| c) };
    let mix = |t: f32, b: f32| dec((enc(t) * top.a + enc(b) * bottom.a * (1.0 - top.a)) / a);
    Color { r: mix(top.r, bottom.r), g: mix(top.g, bottom.g), b: mix(top.b, bottom.b), a }
}

fn set_width(el: El, length: Length) -> El {
    match length {
        Length::Px(v) => el.w(v),
        Length::Full => el.w_full(),
        Length::Fraction(f) => el.w_frac(f),
    }
}

fn set_height(el: El, length: Length) -> El {
    match length {
        Length::Px(v) => el.h(v),
        Length::Full => el.h_full(),
        // Rune has no fractional height; leave the element's height alone.
        Length::Fraction(_) => el,
    }
}

fn set_min_width(el: El, length: Length) -> El {
    match length {
        Length::Px(v) => el.min_w(v),
        _ => el,
    }
}

fn set_max_width(el: El, length: Length) -> El {
    match length {
        Length::Px(v) => el.max_w(v),
        _ => el,
    }
}

fn set_min_height(el: El, length: Length) -> El {
    match length {
        Length::Px(v) => el.min_h(v),
        _ => el,
    }
}

fn set_max_height(el: El, length: Length) -> El {
    match length {
        Length::Px(v) => el.max_h(v),
        _ => el,
    }
}
