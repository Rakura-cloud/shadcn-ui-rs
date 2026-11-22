//! shadcn/ui `InputOTP`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/input-otp.tsx`.
//!
//! The web component is one hidden `<input>` drawn as slots. Here each slot is a focusable box and
//! the group handles keys while focus is inside it: typed text is appended (up to the length),
//! Backspace removes the last character, and focus follows to the next empty slot. The value is
//! the caller's state. Differences: the active slot's
//! border keeps its colour (the 3 pt focus ring marks it); slots are Tab stops.

use rune::{Cycle, El, Key, LoopSpec, Transition, Tx, col, el, icon, row, text};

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
/// The TSX slot's class string (with its `data-[active=true]` states, which the focus ring replaces).
pub const SLOT_CLASSES: &str = "relative flex h-9 w-9 items-center justify-center border-y border-r border-input text-sm shadow-xs transition-all outline-none first:rounded-l-md first:border-l last:rounded-r-md dark:bg-input/30";

/// Wires the root: `(root element, the value so far, length, the OTP's key)`.
type Act = Box<dyn FnOnce(El, &str, usize, &str) -> El>;

pub struct InputOTP {
    key: String,
    value: String,
    length: usize,
    groups: Vec<usize>,
    disabled: bool,
    invalid: bool,
    aria_label: Option<String>,
    class: String,
    acts: Vec<Act>,
}

impl InputOTP {
    /// `length` slots in one group; split them with [`InputOTP::groups`].
    pub fn new(length: usize) -> InputOTP {
        InputOTP {
            key: "otp".to_string(),
            value: String::new(),
            length,
            groups: vec![length],
            disabled: false,
            invalid: false,
            aria_label: None,
            class: String::new(),
            acts: Vec::new(),
        }
    }

    /// Names this input; its slot keys start with it (default `otp`). Give each OTP on a page its
    /// own, or typing moves focus into whichever was built first.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// The accessible name; the default is "One-time code".
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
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

    /// Called with the new value as characters are typed or deleted.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, String) + 'static) -> Self {
        self.acts.push(Box::new(move |el, value, length, key| {
            let (value, scope) = (value.to_string(), key.to_string());
            el.on_key(move |s: &mut S, key, tx: &mut Tx| {
                if key.mods.cmd || key.mods.ctrl {
                    return false;
                }
                let next = match &key.key {
                    Key::Text(t) if !t.trim().is_empty() => {
                        let mut v = value.clone();
                        for c in t.chars().filter(|c| !c.is_whitespace()) {
                            if v.chars().count() < length {
                                v.push(c);
                            }
                        }
                        v
                    }
                    Key::Backspace => {
                        let mut v = value.clone();
                        v.pop();
                        v
                    }
                    _ => return false,
                };
                let focus = next.chars().count().min(length.saturating_sub(1));
                f(s, next);
                tx.focus(format!("{scope}-{focus}"), true);
                true
            })
        }));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let container = Style::parse(&merge_classes([CONTAINER_CLASSES, &self.class]), theme);
        let slot_style = Style::parse(SLOT_CLASSES, theme);
        let ring = if self.invalid { theme.invalid_ring() } else { theme.colors.ring.alpha(0.5) };
        let radius = theme.radius_md();
        let chars: Vec<char> = self.value.chars().collect();
        let mut root = container
            .apply(row(), theme)
            .role("group")
            .key(self.key.clone())
            .label(self.aria_label.clone().unwrap_or_else(|| "One-time code".to_string()));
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
                let mut slot = slot_style.apply(col(), theme).key(format!("{}-{index}", self.key)).items_center().justify_center();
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
                if self.disabled {
                    slot = slot.disabled(true);
                } else {
                    slot = slot.focusable(true).focus_ring(3.0, 0.0, ring);
                }
                if let Some(c) = chars.get(index) {
                    slot = slot.child(text(c.to_string()).font(slot_style.text_style()).color(theme.colors.foreground).single_line());
                } else if !self.disabled && index == chars.len() {
                    // The fake caret: `h-4 w-px bg-foreground`, only in the active slot (the first empty one: a loop on
                    // every empty slot would keep the window awake) and drawn only while it has focus.
                    slot = slot.child(
                        el().size(1.0, 16.0)
                            .focus_fill(theme.colors.foreground)
                            .transition(Transition::none())
                            .looping(LoopSpec::cycle(CARET)),
                    );
                }
                group = group.child(slot);
                index += 1;
            }
            root = root.child(group);
        }
        if !self.disabled {
            for act in self.acts {
                root = act(root, &self.value, self.length, &self.key);
            }
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_grouped_slots() {
        for theme in [Theme::light(), Theme::dark()] {
            let _ = InputOTP::new(6).groups([3, 3]).value("12").on_change(|_: &mut (), _| {}).build(&theme);
            let _ = InputOTP::new(4).disabled(true).invalid(true).build(&theme);
        }
        assert_eq!(InputOTP::new(1).groups([2, 2]).length, 4);
    }
}
