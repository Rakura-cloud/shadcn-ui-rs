//! A shadcn-ui-rs theme from the create page: base color neutral, theme neutral, chart color neutral, radius default, menu accent subtle.
//!
//! ```ignore
//! let theme = if dark { theme::dark() } else { theme::light() };
//! ```

#![cfg_attr(rustfmt, rustfmt::skip)]

use rune::{oklch, oklcha};
use shadcn_ui_rs::{Colors, Theme};

/// The light appearance.
pub fn light() -> Theme {
    Theme {
        colors: Colors {
            background: oklch(1.0, 0.0, 0.0),
            foreground: oklch(0.145, 0.0, 0.0),
            card: oklch(1.0, 0.0, 0.0),
            card_foreground: oklch(0.145, 0.0, 0.0),
            popover: oklch(1.0, 0.0, 0.0),
            popover_foreground: oklch(0.145, 0.0, 0.0),
            primary: oklch(0.205, 0.0, 0.0),
            primary_foreground: oklch(0.985, 0.0, 0.0),
            secondary: oklch(0.97, 0.0, 0.0),
            secondary_foreground: oklch(0.205, 0.0, 0.0),
            muted: oklch(0.97, 0.0, 0.0),
            muted_foreground: oklch(0.556, 0.0, 0.0),
            accent: oklch(0.97, 0.0, 0.0),
            accent_foreground: oklch(0.205, 0.0, 0.0),
            destructive: oklch(0.577, 0.245, 27.325),
            border: oklch(0.922, 0.0, 0.0),
            input: oklch(0.922, 0.0, 0.0),
            ring: oklch(0.708, 0.0, 0.0),
            sidebar: oklch(0.985, 0.0, 0.0),
            sidebar_foreground: oklch(0.145, 0.0, 0.0),
            sidebar_primary: oklch(0.205, 0.0, 0.0),
            sidebar_primary_foreground: oklch(0.985, 0.0, 0.0),
            sidebar_accent: oklch(0.97, 0.0, 0.0),
            sidebar_accent_foreground: oklch(0.205, 0.0, 0.0),
            sidebar_border: oklch(0.922, 0.0, 0.0),
            sidebar_ring: oklch(0.708, 0.0, 0.0),
            chart: [oklch(0.87, 0.0, 0.0), oklch(0.556, 0.0, 0.0), oklch(0.439, 0.0, 0.0), oklch(0.371, 0.0, 0.0), oklch(0.269, 0.0, 0.0)],
            ..Theme::light().colors
        },
        radius: 10.0,
        ..Theme::light()
    }
}

/// The dark appearance.
pub fn dark() -> Theme {
    Theme {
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
            accent: oklch(0.269, 0.0, 0.0),
            accent_foreground: oklch(0.985, 0.0, 0.0),
            destructive: oklch(0.704, 0.191, 22.216),
            border: oklcha(1.0, 0.0, 0.0, 0.1),
            input: oklcha(1.0, 0.0, 0.0, 0.15),
            ring: oklch(0.556, 0.0, 0.0),
            sidebar: oklch(0.205, 0.0, 0.0),
            sidebar_foreground: oklch(0.985, 0.0, 0.0),
            sidebar_primary: oklch(0.488, 0.243, 264.376),
            sidebar_primary_foreground: oklch(0.985, 0.0, 0.0),
            sidebar_accent: oklch(0.269, 0.0, 0.0),
            sidebar_accent_foreground: oklch(0.985, 0.0, 0.0),
            sidebar_border: oklcha(1.0, 0.0, 0.0, 0.1),
            sidebar_ring: oklch(0.556, 0.0, 0.0),
            chart: [oklch(0.87, 0.0, 0.0), oklch(0.556, 0.0, 0.0), oklch(0.439, 0.0, 0.0), oklch(0.371, 0.0, 0.0), oklch(0.269, 0.0, 0.0)],
            ..Theme::dark().colors
        },
        radius: 10.0,
        ..Theme::dark()
    }
}
