//! A shadcn-ui-rs theme from the create page: base color zinc, theme blue, chart color amber, radius large, menu accent bold.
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
            foreground: oklch(0.141, 0.005, 285.823),
            card: oklch(1.0, 0.0, 0.0),
            card_foreground: oklch(0.141, 0.005, 285.823),
            popover: oklch(1.0, 0.0, 0.0),
            popover_foreground: oklch(0.141, 0.005, 285.823),
            primary: oklch(0.488, 0.243, 264.376),
            primary_foreground: oklch(0.97, 0.014, 254.604),
            secondary: oklch(0.967, 0.001, 286.375),
            secondary_foreground: oklch(0.21, 0.006, 285.885),
            muted: oklch(0.967, 0.001, 286.375),
            muted_foreground: oklch(0.552, 0.016, 285.938),
            accent: oklch(0.488, 0.243, 264.376),
            accent_foreground: oklch(0.97, 0.014, 254.604),
            destructive: oklch(0.577, 0.245, 27.325),
            border: oklch(0.92, 0.004, 286.32),
            input: oklch(0.92, 0.004, 286.32),
            ring: oklch(0.705, 0.015, 286.067),
            sidebar: oklch(0.985, 0.0, 0.0),
            sidebar_foreground: oklch(0.141, 0.005, 285.823),
            sidebar_primary: oklch(0.546, 0.245, 262.881),
            sidebar_primary_foreground: oklch(0.97, 0.014, 254.604),
            sidebar_accent: oklch(0.967, 0.001, 286.375),
            sidebar_accent_foreground: oklch(0.21, 0.006, 285.885),
            sidebar_border: oklch(0.92, 0.004, 286.32),
            sidebar_ring: oklch(0.705, 0.015, 286.067),
            chart: [oklch(0.879, 0.169, 91.605), oklch(0.769, 0.188, 70.08), oklch(0.666, 0.179, 58.318), oklch(0.555, 0.163, 48.998), oklch(0.473, 0.137, 46.201)],
            ..Theme::light().colors
        },
        radius: 14.0,
        ..Theme::light()
    }
}

/// The dark appearance.
pub fn dark() -> Theme {
    Theme {
        colors: Colors {
            background: oklch(0.141, 0.005, 285.823),
            foreground: oklch(0.985, 0.0, 0.0),
            card: oklch(0.21, 0.006, 285.885),
            card_foreground: oklch(0.985, 0.0, 0.0),
            popover: oklch(0.21, 0.006, 285.885),
            popover_foreground: oklch(0.985, 0.0, 0.0),
            primary: oklch(0.424, 0.199, 265.638),
            primary_foreground: oklch(0.97, 0.014, 254.604),
            secondary: oklch(0.274, 0.006, 286.033),
            secondary_foreground: oklch(0.985, 0.0, 0.0),
            muted: oklch(0.274, 0.006, 286.033),
            muted_foreground: oklch(0.705, 0.015, 286.067),
            accent: oklch(0.424, 0.199, 265.638),
            accent_foreground: oklch(0.97, 0.014, 254.604),
            destructive: oklch(0.704, 0.191, 22.216),
            border: oklcha(1.0, 0.0, 0.0, 0.1),
            input: oklcha(1.0, 0.0, 0.0, 0.15),
            ring: oklch(0.552, 0.016, 285.938),
            sidebar: oklch(0.21, 0.006, 285.885),
            sidebar_foreground: oklch(0.985, 0.0, 0.0),
            sidebar_primary: oklch(0.623, 0.214, 259.815),
            sidebar_primary_foreground: oklch(0.97, 0.014, 254.604),
            sidebar_accent: oklch(0.274, 0.006, 286.033),
            sidebar_accent_foreground: oklch(0.985, 0.0, 0.0),
            sidebar_border: oklcha(1.0, 0.0, 0.0, 0.1),
            sidebar_ring: oklch(0.552, 0.016, 285.938),
            chart: [oklch(0.879, 0.169, 91.605), oklch(0.769, 0.188, 70.08), oklch(0.666, 0.179, 58.318), oklch(0.555, 0.163, 48.998), oklch(0.473, 0.137, 46.201)],
            ..Theme::dark().colors
        },
        radius: 14.0,
        ..Theme::dark()
    }
}
