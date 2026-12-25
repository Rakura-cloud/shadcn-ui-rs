//! shadcn/ui `InputOTP`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/input-otp.tsx`.
//!
//! One see-through text field over the slots, as on the web, so a phone raises its keyboard and a paste fills them
//! all. The value is a `TextEdit` in the caller's state, as for [`super::Input`]; the field keeps it to `length`
//! characters without spaces, and typing always goes on at the end.

use std::any::Any;
use std::rc::Rc;

use rune::{Color, Cycle, El, Key, LoopSpec, TextEdit, TextStyle, Transition, Tx, col, el, icon, row, text, text_input};

use crate::icons::MINUS;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// `animate-caret-blink`: 1.25 s, opacity 1 at 0 / 70 / 100 %, 0 at 20 / 50 %, `ease-out` between the keyframes
/// (a Cycle interpolates linearly, so each ease is four steps).
const CARET: Cycle = Cycle {
    period: 1.25,
    phase: 0.0,
    stops: &[
        (0.0, 1.0),
        (0.05, 0.622),
        (0.1, 0.315),
        (0.15, 0.093),
        (0.2, 0.0),
        (0.5, 0.0),
        (0.55, 0.378),
        (0.6, 0.685),
        (0.65, 0.907),
        (0.7, 1.0),
        (1.0, 1.0),
    ],
    still: 1.0,
    fps: 60.0,
};

/// The TSX container's class string.
pub const CONTAINER_CLASSES: &str = "flex items-center gap-2 has-disabled:opacity-50";
/// The TSX slot's class string (its `data-[active=true]` states are drawn in `build`).
pub const SLOT_CLASSES: &str = "relative flex h-9 w-9 items-center justify-center border-y border-r border-input text-sm shadow-xs transition-all outline-none first:rounded-l-md first:border-l last:rounded-r-md dark:bg-input/30";

/// Runs after an edit, with the app's state.
type Changed = Rc<dyn Fn(&mut dyn Any, &mut Tx)>;
/// Wires the field: `(field, length, what to run after an edit)`.
type Edit = Box<dyn FnOnce(El, usize, Option<Changed>) -> El>;

/// What a code of `length` characters keeps of `text`.
fn clean(text: &str, length: usize) -> String {
    text.chars().filter(|c| !c.is_whitespace()).take(length).collect()
}

pub struct InputOTP {
    key: String,
    edit: TextEdit,
    length: usize,
    groups: Vec<usize>,
    disabled: bool,
    invalid: bool,
    aria_label: Option<String>,
    class: String,
    access: Option<Edit>,
    changed: Option<Changed>,
}

impl InputOTP {
    /// `length` slots in one group; split them with [`InputOTP::groups`].
    pub fn new(length: usize) -> InputOTP {
        InputOTP {
            key: "otp".to_string(),
            edit: TextEdit::new(""),
            length,
            groups: vec![length],
            disabled: false,
            invalid: false,
            aria_label: None,
            class: String::new(),
            access: None,
            changed: None,
        }
    }

    /// Names this input (default `otp`). Give each OTP side by side its own.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// The accessible name; the default is "One-time code".
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn value(mut self, edit: &TextEdit) -> Self {
        self.edit = edit.clone();
        self
    }

    /// Slot counts per group, drawn with a separator between: `[3, 3]`.
    pub fn groups(mut self, groups: impl IntoIterator<Item = usize>) -> Self {
        self.groups = groups.into_iter().collect();
        self.length = self.groups.iter().sum();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// Reaches the code the field edits.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static) -> Self {
        self.access = Some(Box::new(move |el, length, changed| {
            let f = Rc::new(f);
            let (edit, key) = (f.clone(), f.clone());
            el.on_edit(move |s: &mut S| edit(s))
                // The caret stays at the end: the slots have no place for it anywhere else.
                .on_input_key(move |s: &mut S, ev, _| {
                    let edit = key(s);
                    if matches!(ev.key, Key::Left | Key::Right | Key::Up | Key::Down | Key::Home | Key::End) {
                        edit.set_caret(edit.text.len());
                        return true;
                    }
                    false
                })
                .on_input_change(move |s: &mut S, tx| {
                    let edit = f(s);
                    let kept = clean(&edit.text, length);
                    if kept != edit.text {
                        edit.replace_text(kept);
                    }
                    if let Some(changed) = &changed {
                        changed(s, tx);
                    }
                })
        }));
        self
    }

    /// Called after each edit, with the new code in the state: `onComplete` is this with a look at its length.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.changed = Some(Rc::new(move |any, tx| {
            let s = any.downcast_mut::<S>();
            debug_assert!(s.is_some(), "an InputOTP's on_change takes the state type of its on_edit");
            if let Some(s) = s {
                f(s, tx)
            }
        }));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let container = Style::parse(&merge_classes([CONTAINER_CLASSES, &self.class]), theme);
        let slot_style = Style::parse(SLOT_CLASSES, theme);
        // `data-[active=true]:border-ring ring-[3px] ring-ring/50`, and its `aria-invalid` pair.
        let (active_border, ring) =
            if self.invalid { (theme.colors.destructive, theme.invalid_ring()) } else { (theme.colors.ring, theme.colors.ring.alpha(0.5)) };
        let radius = theme.radius_md();
        let chars: Vec<char> = self.edit.text.chars().collect();
        // The slots typing goes to: the selected ones, else the one at the caret.
        let (from, to) = self.edit.range();
        let slot_at = |byte: usize| self.edit.text[..byte].chars().count();
        let (from, to) = (slot_at(from), slot_at(to));
        let caret_slot = from.min(self.length.saturating_sub(1));
        let focused = self.edit.focused && !self.disabled;
        let active = |i: usize| focused && if from == to { i == caret_slot } else { (from..to).contains(&i) };
        let mut root = container.apply(row(), theme).key(self.key.clone());
        if self.disabled {
            root = root.layer_opacity(container.disabled_opacity.unwrap_or(0.5));
        }
        let mut index = 0usize;
        for (g, size) in self.groups.iter().enumerate() {
            if g > 0 {
                root = root.child(el().child(icon(&MINUS, 24.0).a11y_hidden().color(theme.colors.foreground)));
            }
            let mut group = row().items_center();
            for k in 0..*size {
                let (first, last) = (k == 0, k + 1 == *size);
                let mut slot = slot_style.apply(col(), theme).a11y_hidden().items_center().justify_center();
                // Slots after the first draw their left border over the neighbour's right one.
                slot = if first { slot.size(36.0, 36.0) } else { slot.size(37.0, 36.0).ml(-1.0) };
                slot = slot.corners([
                    if first { radius } else { 0.0 },
                    if last { radius } else { 0.0 },
                    if last { radius } else { 0.0 },
                    if first { radius } else { 0.0 },
                ]);
                // `border-y border-r` (+ `first:border-l`): the parser has no per-side borders.
                slot = slot.border(1.0, if self.invalid { theme.colors.destructive } else { theme.colors.input });
                if active(index) {
                    slot = slot.border(1.0, active_border).outline(3.0, 0.0, ring).paint_order(10);
                }
                if let Some(c) = chars.get(index) {
                    slot = slot.child(text(c.to_string()).font(slot_style.text_style()).color(theme.colors.foreground).single_line());
                } else if active(index) {
                    // The fake caret: `h-4 w-px bg-foreground`.
                    slot = slot.child(
                        el().size(1.0, 16.0).fill(theme.colors.foreground).transition(Transition::none()).looping(LoopSpec::cycle(CARET)),
                    );
                }
                group = group.child(slot);
                index += 1;
            }
            root = root.child(group);
        }
        // The field itself covers the slots. Its text is see-through and a point high, so a press anywhere puts the
        // caret at the end.
        let name = self.aria_label.unwrap_or_else(|| "One-time code".to_string());
        let mut field = text_input(&self.edit, TextStyle::new(1.0, 400.0).lh(36.0))
            .single_line()
            .key("input")
            .label(name)
            .invalid(self.invalid)
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .color(Color::TRANSPARENT)
            .caret(Color::TRANSPARENT, Color::TRANSPARENT)
            .no_focus_ring();
        if self.disabled {
            field = field.inert().disabled(true);
        } else if let Some(access) = self.access {
            field = access(field, self.length, self.changed);
        }
        root.child(field)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_grouped_slots() {
        for theme in [Theme::light(), Theme::dark()] {
            let code = TextEdit::new("12");
            let _ = InputOTP::new(6).groups([3, 3]).value(&code).on_edit(|s: &mut TextEdit| s).build(&theme);
            let _ = InputOTP::new(4).disabled(true).invalid(true).build(&theme);
        }
        assert_eq!(InputOTP::new(1).groups([2, 2]).length, 4);
        assert_eq!(clean(" 123 456 7", 6), "123456");
    }
}
