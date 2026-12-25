//! The shadcn/ui theme: CSS-variable tokens from `ref/ui/apps/v4/app/globals.css`, in both
//! appearances. Every value is authored in OKLCH, exactly as the stylesheet writes it; convert
//! from CSS px to Rune points 1:1 (the gallery renders at one point per CSS pixel).
//!
//! ```ignore
//! let theme = Theme::default().primary(rune::oklch(0.55, 0.2, 260.0)).radius(12.0);
//! let dark = Theme::dark();
//! ```

use rune::{Color, oklch, oklcha};

/// The shadcn default (`new-york-v4`) palette. Field names are the CSS variable names with `-`
/// turned into `_`: `--primary-foreground` is [`Colors::primary_foreground`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub background: Color,
    pub foreground: Color,
    pub card: Color,
    pub card_foreground: Color,
    pub popover: Color,
    pub popover_foreground: Color,
    pub primary: Color,
    pub primary_foreground: Color,
    pub secondary: Color,
    pub secondary_foreground: Color,
    pub muted: Color,
    pub muted_foreground: Color,
    pub accent: Color,
    pub accent_foreground: Color,
    pub destructive: Color,
    pub destructive_foreground: Color,
    pub border: Color,
    pub input: Color,
    pub ring: Color,
    /// `--chart-1` to `--chart-5`.
    pub chart: [Color; 5],
    /// `--sidebar`: the sidebar's own palette.
    pub sidebar: Color,
    pub sidebar_foreground: Color,
    pub sidebar_primary: Color,
    pub sidebar_primary_foreground: Color,
    pub sidebar_accent: Color,
    pub sidebar_accent_foreground: Color,
    pub sidebar_border: Color,
    pub sidebar_ring: Color,
}

/// One appearance of a shadcn theme. [`Theme::default`] is light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub dark: bool,
    pub colors: Colors,
    /// `--radius`, in points. The default is shadcn's `0.625rem` (10 px).
    pub radius: f32,
    /// The primary pointer can't hover (a phone's touch screen). A navigation menu and a chart's tooltip open on a tap
    /// instead; a tooltip or hover card only opens if its trigger does it. Set it from `Cx::hover_none`; false by default.
    pub touch: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

impl Theme {
    /// shadcn's `:root` tokens.
    pub fn light() -> Self {
        Theme {
            dark: false,
            colors: Colors {
                background: oklch(1.0, 0.0, 0.0),
                foreground: oklch(0.0, 0.0, 0.0),
                card: oklch(1.0, 0.0, 0.0),
                card_foreground: oklch(0.0, 0.0, 0.0),
                popover: oklch(1.0, 0.0, 0.0),
                popover_foreground: oklch(0.0, 0.0, 0.0),
                primary: oklch(0.0, 0.0, 0.0),
                primary_foreground: oklch(0.985, 0.0, 0.0),
                secondary: oklch(0.97, 0.0, 0.0),
                secondary_foreground: oklch(0.205, 0.0, 0.0),
                muted: oklch(0.97, 0.0, 0.0),
                muted_foreground: oklch(0.556, 0.0, 0.0),
                accent: oklch(0.97, 0.0, 0.0),
                accent_foreground: oklch(0.205, 0.0, 0.0),
                destructive: oklch(0.577, 0.245, 27.325),
                destructive_foreground: oklch(0.97, 0.01, 17.0),
                border: oklch(0.922, 0.0, 0.0),
                input: oklch(0.922, 0.0, 0.0),
                ring: oklch(0.708, 0.0, 0.0),
                chart: [
                    oklch(0.87, 0.0, 0.0),
                    oklch(0.556, 0.0, 0.0),
                    oklch(0.439, 0.0, 0.0),
                    oklch(0.371, 0.0, 0.0),
                    oklch(0.269, 0.0, 0.0),
                ],
                sidebar: oklch(0.985, 0.0, 0.0),
                sidebar_foreground: oklch(0.0, 0.0, 0.0),
                sidebar_primary: oklch(0.205, 0.0, 0.0),
                sidebar_primary_foreground: oklch(0.985, 0.0, 0.0),
                sidebar_accent: oklch(0.97, 0.0, 0.0),
                sidebar_accent_foreground: oklch(0.205, 0.0, 0.0),
                sidebar_border: oklch(0.922, 0.0, 0.0),
                sidebar_ring: oklch(0.708, 0.0, 0.0),
            },
            radius: 10.0,
            touch: false,
        }
    }

    /// shadcn's `.dark` tokens.
    pub fn dark() -> Self {
        Theme {
            dark: true,
            colors: Colors {
                background: oklch(0.145, 0.0, 0.0),
                foreground: oklch(0.985, 0.0, 0.0),
                card: oklch(0.205, 0.0, 0.0),
                card_foreground: oklch(0.985, 0.0, 0.0),
                popover: oklch(0.205, 0.0, 0.0),
                popover_foreground: oklch(0.985, 0.0, 0.0),
                primary: oklch(0.922, 0.0, 0.0),
                primary_foreground: oklch(0.205, 0.0, 0.0),
                secondary: oklch(0.269, 0.0, 0.0),
                secondary_foreground: oklch(0.985, 0.0, 0.0),
                muted: oklch(0.269, 0.0, 0.0),
                muted_foreground: oklch(0.708, 0.0, 0.0),
                accent: oklch(0.371, 0.0, 0.0),
                accent_foreground: oklch(0.985, 0.0, 0.0),
                destructive: oklch(0.704, 0.191, 22.216),
                destructive_foreground: oklch(0.58, 0.22, 27.0),
                border: oklcha(1.0, 0.0, 0.0, 0.10),
                input: oklcha(1.0, 0.0, 0.0, 0.15),
                ring: oklch(0.556, 0.0, 0.0),
                chart: [
                    oklch(0.87, 0.0, 0.0),
                    oklch(0.556, 0.0, 0.0),
                    oklch(0.439, 0.0, 0.0),
                    oklch(0.371, 0.0, 0.0),
                    oklch(0.269, 0.0, 0.0),
                ],
                sidebar: oklch(0.205, 0.0, 0.0),
                sidebar_foreground: oklch(0.985, 0.0, 0.0),
                sidebar_primary: oklch(0.488, 0.243, 264.376),
                sidebar_primary_foreground: oklch(0.985, 0.0, 0.0),
                sidebar_accent: oklch(0.269, 0.0, 0.0),
                sidebar_accent_foreground: oklch(0.985, 0.0, 0.0),
                sidebar_border: oklcha(1.0, 0.0, 0.0, 0.1),
                sidebar_ring: oklch(0.439, 0.0, 0.0),
            },
            radius: 10.0,
            touch: false,
        }
    }

    /// `--radius-sm`: `calc(var(--radius) * 0.6)`.
    pub fn radius_sm(&self) -> f32 {
        self.radius * 0.6
    }

    /// The focus ring of an invalid field, `aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40`,
    /// for the parts that draw their ring by hand (a class string goes through `tw::with_invalid`).
    pub fn invalid_ring(&self) -> Color {
        self.colors.destructive.alpha(self.colors.destructive.a * if self.dark { 0.4 } else { 0.2 })
    }

    /// `--radius-md`: `calc(var(--radius) * 0.8)`.
    pub fn radius_md(&self) -> f32 {
        self.radius * 0.8
    }

    /// `--radius-lg`: `var(--radius)`.
    pub fn radius_lg(&self) -> f32 {
        self.radius
    }

    /// `--radius-xl`: `calc(var(--radius) * 1.4)`.
    pub fn radius_xl(&self) -> f32 {
        self.radius * 1.4
    }

    /// `--radius-2xl`: `calc(var(--radius) * 1.8)`.
    pub fn radius_2xl(&self) -> f32 {
        self.radius * 1.8
    }

    /// `--radius-3xl`: `calc(var(--radius) * 2.2)`.
    pub fn radius_3xl(&self) -> f32 {
        self.radius * 2.2
    }

    /// `--radius-4xl`: `calc(var(--radius) * 2.6)`.
    pub fn radius_4xl(&self) -> f32 {
        self.radius * 2.6
    }

    /// A token by its Tailwind class name: `"primary"`, `"primary-foreground"`, `"card"`, …
    /// Also `"white"`, `"black"` and `"transparent"`.
    pub fn color(&self, token: &str) -> Option<Color> {
        let c = &self.colors;
        Some(match token {
            "background" => c.background,
            "foreground" => c.foreground,
            "card" => c.card,
            "card-foreground" => c.card_foreground,
            "popover" => c.popover,
            "popover-foreground" => c.popover_foreground,
            "primary" => c.primary,
            "primary-foreground" => c.primary_foreground,
            "secondary" => c.secondary,
            "secondary-foreground" => c.secondary_foreground,
            "muted" => c.muted,
            "muted-foreground" => c.muted_foreground,
            "accent" => c.accent,
            "accent-foreground" => c.accent_foreground,
            "destructive" => c.destructive,
            "destructive-foreground" => c.destructive_foreground,
            "border" => c.border,
            "input" => c.input,
            "ring" => c.ring,
            "white" => Color::WHITE,
            "black" => Color::BLACK,
            "transparent" => Color::TRANSPARENT,
            _ => return None,
        })
    }
}

macro_rules! color_builders {
    ($($field:ident),* $(,)?) => {
        impl Theme {
            $(
                /// Replace this palette token.
                pub fn $field(mut self, color: Color) -> Self {
                    self.colors.$field = color;
                    self
                }
            )*
        }
    };
}

color_builders!(
    background,
    foreground,
    card,
    card_foreground,
    popover,
    popover_foreground,
    primary,
    primary_foreground,
    secondary,
    secondary_foreground,
    muted,
    muted_foreground,
    accent,
    accent_foreground,
    destructive,
    destructive_foreground,
    border,
    input,
    ring,
);

impl Theme {
    /// Replace `--radius` (in points).
    pub fn touch(mut self, touch: bool) -> Self {
        self.touch = touch;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_tokens_match_globals_css() {
        let t = Theme::light();
        assert!(!t.dark);
        assert_eq!(t.colors.background, oklch(1.0, 0.0, 0.0));
        assert_eq!(t.colors.foreground, oklch(0.0, 0.0, 0.0));
        assert_eq!(t.colors.primary, oklch(0.0, 0.0, 0.0));
        assert_eq!(t.colors.primary_foreground, oklch(0.985, 0.0, 0.0));
        assert_eq!(t.colors.destructive, oklch(0.577, 0.245, 27.325));
        assert_eq!(t.colors.border, oklch(0.922, 0.0, 0.0));
        assert_eq!(t.radius, 10.0);
    }

    #[test]
    fn dark_tokens_match_globals_css() {
        let t = Theme::dark();
        assert!(t.dark);
        assert_eq!(t.colors.background, oklch(0.145, 0.0, 0.0));
        assert_eq!(t.colors.primary, oklch(0.922, 0.0, 0.0));
        assert_eq!(t.colors.primary_foreground, oklch(0.205, 0.0, 0.0));
        assert_eq!(t.colors.border, oklcha(1.0, 0.0, 0.0, 0.10));
        assert_eq!(t.colors.input, oklcha(1.0, 0.0, 0.0, 0.15));
    }

    #[test]
    fn radius_scale_is_derived_from_the_base_radius() {
        let t = Theme::default().radius(12.0);
        assert!((t.radius_sm() - 7.2).abs() < 1e-4);
        assert!((t.radius_md() - 9.6).abs() < 1e-4);
        assert_eq!(t.radius_lg(), 12.0);
        assert!((t.radius_xl() - 16.8).abs() < 1e-4);
        assert!((t.radius_2xl() - 21.6).abs() < 1e-4);
    }

    #[test]
    fn builders_override_tokens() {
        let red = oklch(0.6, 0.2, 25.0);
        let t = Theme::default().primary(red).background(Color::BLACK).radius(14.0);
        assert_eq!(t.colors.primary, red);
        assert_eq!(t.colors.background, Color::BLACK);
        assert_eq!(t.radius, 14.0);
        // Everything else keeps the light defaults.
        assert_eq!(t.colors.foreground, Theme::light().colors.foreground);
    }

    #[test]
    fn token_lookup() {
        let t = Theme::default();
        assert_eq!(t.color("primary"), Some(t.colors.primary));
        assert_eq!(t.color("primary-foreground"), Some(t.colors.primary_foreground));
        assert_eq!(t.color("white"), Some(Color::WHITE));
        assert_eq!(t.color("nope"), None);
    }
}
