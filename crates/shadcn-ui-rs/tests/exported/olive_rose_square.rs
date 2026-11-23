//! A shadcn-ui-rs theme from the create page: base color olive, theme rose, chart color rose, radius none, menu accent subtle.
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
            foreground: oklch(0.153, 0.006, 107.1),
            card: oklch(1.0, 0.0, 0.0),
            card_foreground: oklch(0.153, 0.006, 107.1),
            popover: oklch(1.0, 0.0, 0.0),
            popover_foreground: oklch(0.153, 0.006, 107.1),
            primary: oklch(0.514, 0.222, 16.935),
            primary_foreground: oklch(0.969, 0.015, 12.422),
            secondary: oklch(0.967, 0.001, 286.375),
            secondary_foreground: oklch(0.21, 0.006, 285.885),
            muted: oklch(0.966, 0.005, 106.5),
            muted_foreground: oklch(0.58, 0.031, 107.3),
            accent: oklch(0.966, 0.005, 106.5),
            accent_foreground: oklch(0.228, 0.013, 107.4),
            destructive: oklch(0.577, 0.245, 27.325),
            border: oklch(0.93, 0.007, 106.5),
            input: oklch(0.93, 0.007, 106.5),
            ring: oklch(0.737, 0.021, 106.9),
            sidebar: oklch(0.988, 0.003, 106.5),
            sidebar_foreground: oklch(0.153, 0.006, 107.1),
            sidebar_primary: oklch(0.586, 0.253, 17.585),
            sidebar_primary_foreground: oklch(0.969, 0.015, 12.422),
            sidebar_accent: oklch(0.966, 0.005, 106.5),
            sidebar_accent_foreground: oklch(0.228, 0.013, 107.4),
            sidebar_border: oklch(0.93, 0.007, 106.5),
            sidebar_ring: oklch(0.737, 0.021, 106.9),
            chart: [oklch(0.81, 0.117, 11.638), oklch(0.645, 0.246, 16.439), oklch(0.586, 0.253, 17.585), oklch(0.514, 0.222, 16.935), oklch(0.455, 0.188, 13.697)],
            ..Theme::light().colors
        },
        radius: 0.0,
        ..Theme::light()
    }
}

/// The dark appearance.
pub fn dark() -> Theme {
    Theme {
        colors: Colors {
            background: oklch(0.153, 0.006, 107.1),
            foreground: oklch(0.988, 0.003, 106.5),
            card: oklch(0.228, 0.013, 107.4),
            card_foreground: oklch(0.988, 0.003, 106.5),
            popover: oklch(0.228, 0.013, 107.4),
            popover_foreground: oklch(0.988, 0.003, 106.5),
            primary: oklch(0.455, 0.188, 13.697),
            primary_foreground: oklch(0.969, 0.015, 12.422),
            secondary: oklch(0.274, 0.006, 286.033),
            secondary_foreground: oklch(0.985, 0.0, 0.0),
            muted: oklch(0.286, 0.016, 107.4),
            muted_foreground: oklch(0.737, 0.021, 106.9),
            accent: oklch(0.286, 0.016, 107.4),
            accent_foreground: oklch(0.988, 0.003, 106.5),
            destructive: oklch(0.704, 0.191, 22.216),
            border: oklcha(1.0, 0.0, 0.0, 0.1),
            input: oklcha(1.0, 0.0, 0.0, 0.15),
            ring: oklch(0.58, 0.031, 107.3),
            sidebar: oklch(0.21, 0.006, 285.885),
            sidebar_foreground: oklch(0.988, 0.003, 106.5),
            sidebar_primary: oklch(0.645, 0.246, 16.439),
            sidebar_primary_foreground: oklch(0.969, 0.015, 12.422),
            sidebar_accent: oklch(0.286, 0.016, 107.4),
            sidebar_accent_foreground: oklch(0.988, 0.003, 106.5),
            sidebar_border: oklcha(1.0, 0.0, 0.0, 0.1),
            sidebar_ring: oklch(0.58, 0.031, 107.3),
            chart: [oklch(0.81, 0.117, 11.638), oklch(0.645, 0.246, 16.439), oklch(0.586, 0.253, 17.585), oklch(0.514, 0.222, 16.935), oklch(0.455, 0.188, 13.697)],
            ..Theme::dark().colors
        },
        radius: 0.0,
        ..Theme::dark()
    }
}
