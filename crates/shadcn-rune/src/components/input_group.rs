//! shadcn/ui `InputGroup`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/input-group.tsx`.
//!
//! The TSX styles the field from the group with `has-[…]` selectors; Rune has no parent
//! selectors, so the group is told what it holds: [`InputGroup::control`] takes the field (built
//! with [`input_group_input`] or [`input_group_textarea`]), [`InputGroup::addon`] the addons, and
//! the group lays them out by `align`, pulls the field's padding in beside inline addons, and
//! draws the focus ring when focus is anywhere inside (`focus_within_ring`). The ring colour
//! changes, the border colour does not. `ml-auto` on an addon's child has no equivalent: give the
//! addon `justify-between`. `has-[>button]:ml-[-0.45rem]` is left out: pass the margin as a class.

use rune::{El, Icon, col, icon, row};

use super::button::{Button, Size as ButtonSize, Variant as ButtonVariant};
use super::input::Input;
use super::part::part;
use super::textarea::Textarea;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// The group's class string, minus its `has-[…]` selectors (see the module docs).
pub const GROUP_CLASSES: &str = "group/input-group relative flex w-full items-center rounded-md border border-input shadow-xs transition-[color,box-shadow] outline-none dark:bg-input/30 h-9 min-w-0";

const ADDON_BASE: &str = "flex h-auto cursor-text items-center justify-center gap-2 py-1.5 text-sm font-medium text-muted-foreground select-none [&>svg:not([class*='size-'])]:size-4";

part!(
    /// `InputGroupText`: muted text in an addon.
    line InputGroupText,
    "flex items-center gap-2 text-sm font-medium text-muted-foreground [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4"
);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    InlineStart,
    InlineEnd,
    BlockStart,
    BlockEnd,
}

impl Align {
    pub const ALL: [Align; 4] = [Align::InlineStart, Align::InlineEnd, Align::BlockStart, Align::BlockEnd];

    pub const fn classes(self) -> &'static str {
        match self {
            Align::InlineStart => "pl-3",
            Align::InlineEnd => "pr-3",
            Align::BlockStart => "w-full justify-start px-3 pt-3",
            Align::BlockEnd => "w-full justify-start px-3 pb-3",
        }
    }

    const fn is_block(self) -> bool {
        matches!(self, Align::BlockStart | Align::BlockEnd)
    }
}

/// The borderless field for a group: `flex-1 rounded-none border-0 bg-transparent shadow-none`.
pub fn input_group_input() -> Input {
    Input::new().class("flex-1 rounded-none border-0 bg-transparent shadow-none focus-visible:ring-0 dark:bg-transparent")
}

/// The borderless multi-line field for a group.
pub fn input_group_textarea() -> Textarea {
    Textarea::new()
        .class("flex-1 resize-none rounded-none border-0 bg-transparent py-3 shadow-none focus-visible:ring-0 dark:bg-transparent")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSizeKind {
    #[default]
    Xs,
    Sm,
    IconXs,
    IconSm,
}

impl ButtonSizeKind {
    pub const fn classes(self) -> &'static str {
        match self {
            ButtonSizeKind::Xs => "h-6 gap-1 rounded-[5px] px-2 has-[>svg]:px-2 [&>svg:not([class*='size-'])]:size-3.5",
            ButtonSizeKind::Sm => "h-8 gap-1.5 rounded-md px-2.5 has-[>svg]:px-2.5",
            ButtonSizeKind::IconXs => "size-6 rounded-[5px] p-0 has-[>svg]:p-0",
            ButtonSizeKind::IconSm => "size-8 p-0 has-[>svg]:p-0",
        }
    }
}

/// `InputGroupButton`: a ghost [`Button`] with the group's sizes (`xs` by default).
pub fn input_group_button(label: impl Into<String>, size: ButtonSizeKind, theme: &Theme) -> Button {
    Button::new(label)
        .inherited_text(theme.colors.muted_foreground)
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Default)
        .class(format!("flex items-center gap-2 text-sm shadow-none {}", size.classes()))
}

pub struct InputGroupAddon {
    align: Align,
    class: String,
    children: Vec<El>,
    has_button: bool,
}

impl InputGroupAddon {
    pub fn new() -> InputGroupAddon {
        InputGroupAddon { align: Align::InlineStart, class: String::new(), children: Vec::new(), has_button: false }
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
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

    /// A button (an [`input_group_button`]): `has-[>button]:mr-[-0.45rem]` (`ml-` at the start) pulls the addon out
    /// by 7 pt, which Rune can't see from its children.
    pub fn button(mut self, button: El) -> Self {
        self.has_button = true;
        self.child(button)
    }

    /// An icon in the addon's muted colour at `size-4`.
    pub fn icon(self, glyph: &'static Icon, theme: &Theme) -> Self {
        self.child(icon(glyph, 16.0).a11y_hidden().color(theme.colors.muted_foreground))
    }

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        let pull = match (self.has_button, self.align) {
            (true, Align::InlineStart) => "ml-[-0.45rem]",
            (true, Align::InlineEnd) => "mr-[-0.45rem]",
            _ => "",
        };
        Style::parse(&merge_classes([ADDON_BASE, self.align.classes(), pull, &self.class]), theme)
    }

    fn build(self, theme: &Theme) -> (Align, El) {
        let style = self.resolved_style(theme);
        let mut el = style.apply(row(), theme);
        for child in self.children {
            el = el.child(child);
        }
        (self.align, el)
    }
}

impl Default for InputGroupAddon {
    fn default() -> Self {
        Self::new()
    }
}

pub struct InputGroup {
    class: String,
    invalid: bool,
    control: Option<El>,
    addons: Vec<InputGroupAddon>,
}

impl InputGroup {
    pub fn new() -> InputGroup {
        InputGroup { class: String::new(), invalid: false, control: None, addons: Vec::new() }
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

    /// The red border and ring of `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// The field: a built [`input_group_input`] or [`input_group_textarea`].
    pub fn control(mut self, control: El) -> Self {
        self.control = Some(control);
        self
    }

    pub fn addon(mut self, addon: InputGroupAddon) -> Self {
        self.addons.push(addon);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let built: Vec<(Align, El)> = self.addons.into_iter().map(|a| a.build(theme)).collect();
        let has = |a: Align| built.iter().any(|(align, _)| *align == a);
        let block = built.iter().any(|(a, _)| a.is_block());
        let mut classes = merge_classes([GROUP_CLASSES, &self.class]);
        if self.invalid {
            classes.push_str(" border-destructive");
        }
        if block {
            // `has-[>[data-align=block-*]]:h-auto`.
            classes.push_str(" h-auto");
        }
        let style = Style::parse(&classes, theme);
        // `has-[>[data-align=…]]:[&>input]:p*-N`: tighten the field beside its addons.
        let (pl, pr, pb, pt) = (has(Align::InlineStart), has(Align::InlineEnd), has(Align::BlockStart), has(Align::BlockEnd));
        let control = self.control.map(|mut field| {
            if pl {
                field = field.pl(8.0);
            }
            if pr {
                field = field.pr(8.0);
            }
            if pb {
                field = field.pb(12.0);
            }
            if pt {
                field = field.pt(12.0);
            }
            field
        });

        let (mut block_start, mut inline_start, mut inline_end, mut block_end) = (vec![], vec![], vec![], vec![]);
        for (align, el) in built {
            match align {
                Align::BlockStart => block_start.push(el),
                Align::InlineStart => inline_start.push(el),
                Align::InlineEnd => inline_end.push(el),
                Align::BlockEnd => block_end.push(el),
            }
        }
        let inline: Vec<El> = inline_start.into_iter().chain(control).chain(inline_end).collect();

        let ring = if self.invalid {
            theme.colors.destructive.alpha(if theme.dark { 0.4 } else { 0.2 })
        } else {
            theme.colors.ring.alpha(0.5)
        };
        let mut group = style.apply(if block { col() } else { row() }, theme).role("group");
        group = group.focus_within_ring(3.0, 0.0, ring);
        if !block {
            return inline.into_iter().fold(group, |group, el| group.child(el));
        }
        // `h-auto flex-col`: block addons stack above and below the row holding the field.
        for el in block_start {
            group = group.child(el);
        }
        group = group.child(inline.into_iter().fold(row().w_full().items_center(), |r, el| r.child(el)));
        for el in block_end {
            group = group.child(el);
        }
        group
    }
}

impl Default for InputGroup {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons::INFO;
    use rune::TextEdit;

    #[test]
    fn builds_every_alignment() {
        let theme = Theme::light();
        let edit = TextEdit::new("");
        for align in Align::ALL {
            let _ = InputGroup::new()
                .control(input_group_input().value(&edit).build(&theme))
                .addon(InputGroupAddon::new().align(align).icon(&INFO, &theme))
                .addon(InputGroupAddon::new().align(Align::InlineEnd).button(input_group_button("Copy", ButtonSizeKind::Xs, &theme).build(&theme)))
                .invalid(true)
                .build(&theme);
        }
        let _ = InputGroupText::new("https://").build(&theme);
    }
}
