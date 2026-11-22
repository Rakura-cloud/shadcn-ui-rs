//! shadcn/ui `Kbd` and `KbdGroup`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/kbd.tsx`.
//!
//! The TSX's `[[data-slot=tooltip-content]_&]:` classes style a Kbd inside a Tooltip; Tooltip
//! does not restyle its children, so they are left out.

use super::part::part;

part!(
    /// A keyboard key: `Kbd::new("⌘")`, or `Kbd::new("")` with an icon child.
    line Kbd,
    "pointer-events-none inline-flex h-5 w-fit min-w-5 items-center justify-center gap-1 rounded-sm bg-muted px-1 font-sans text-xs font-medium text-muted-foreground select-none [&_svg:not([class*='size-'])]:size-3"
);

part!(
    /// Keys side by side.
    box KbdGroup,
    "inline-flex items-center gap-1"
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;
    use crate::tw::Length;

    #[test]
    fn metrics_match_shadcn() {
        let theme = Theme::light();
        let s = Kbd::new("K").style(&theme);
        assert_eq!(s.height, Some(Length::Px(20.0)));
        assert_eq!(s.min_width, Some(Length::Px(20.0)));
        assert_eq!(s.padding[1], Some(4.0));
        assert_eq!(s.background, Some(theme.colors.muted));
        let _ = KbdGroup::new().child(Kbd::new("⌘").build(&theme)).child(Kbd::new("K").build(&theme)).build(&theme);
    }
}
