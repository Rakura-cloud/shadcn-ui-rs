//! shadcn/ui `Questionnaire`, ported from `ref/ui/apps/v4/registry/bases/radix/ui/questionnaire.tsx`, the
//! `@shadcn/react` primitive under it and the `cn-questionnaire-*` rules of the `vega` style, the one that follows
//! new-york (new-york-v4 itself has no Questionnaire).
//!
//! One builder stands for the root and its progress, items and actions, one item in sight at a time. What was
//! answered is an [`Answers`] in the caller's state, which the questionnaire edits through the accessor it is given;
//! [`Questionnaire::on_submit`] gets the answers by question, as the web's `FormData` does. The keyboard is the
//! primitive's: Left and Right between questions, Up and Down between answers, letters or numbers to pick one,
//! Return on an answer or Ctrl/Cmd+Return anywhere to go on.
//! Gaps: no answers given beforehand and no validity rule besides "required".

use std::collections::HashMap;
use std::rc::Rc;

use rune::{Cursor, El, Icon, Key, KeyEvent, LiveRegion, TextEdit, TextStyle, Transition, Tx, col, el, icon, row, text};

use super::button::{Button, Variant as ButtonVariant};
use super::input::Input;
use crate::icons;
use crate::motion;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes, with_state};

/// `Questionnaire`'s class string with `cn-questionnaire`.
pub const ROOT_CLASSES: &str = "flex w-full min-w-0 flex-col gap-6";
/// `QuestionnaireChoice`'s class string with `cn-questionnaire-choice`. `data-checked:` is written as
/// `data-[state=checked]:`, and the hover colour of an unchecked one is keyed to it: checked wins in the CSS.
pub const CHOICE_CLASSES: &str = "relative flex min-h-11 cursor-pointer items-start text-start transition-colors outline-none select-none border-input bg-transparent dark:bg-input/20 data-[state=unchecked]:hover:bg-muted/50 dark:data-[state=unchecked]:hover:bg-input/20 data-[state=checked]:border-primary/40 data-[state=checked]:bg-muted dark:data-[state=checked]:bg-muted focus-visible:border-ring focus-visible:ring-ring/50 gap-3 rounded-md border px-4 py-3.5 text-sm shadow-xs focus-visible:ring-[3px]";
/// `cn-questionnaire-shortcut`.
pub const SHORTCUT_CLASSES: &str = "border-input bg-background text-muted-foreground size-5 items-center justify-center rounded-md border font-mono text-[0.625rem] font-medium leading-none shadow-xs shrink-0 flex";

/// `translate-y-[--spacing(0.45)]`, and `translate-y-0.5` beside a description.
const NUDGE: [f32; 2] = [1.8, 2.0];

/// `CircleIcon` filled: the dot of a chosen radio.
const DOT: Icon = Icon { name: "dot", view: 8.0, body: r#"<circle cx="4" cy="4" r="4" fill="currentColor"/>"# };

/// What a press of a letter or a number picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shortcuts {
    /// A, B, C …
    Letters,
    /// 1 to 9.
    Numbers,
}

impl Shortcuts {
    fn label(self, index: usize) -> Option<String> {
        match self {
            Shortcuts::Letters => (index < 26).then(|| char::from(b'A' + index as u8).to_string()),
            Shortcuts::Numbers => (index < 9).then(|| (index + 1).to_string()),
        }
    }
}

#[derive(Clone, Default)]
struct Answer {
    chosen: Vec<String>,
    text: TextEdit,
    skipped: bool,
    /// Going on was refused, so the item says why.
    attempted: bool,
}

/// What was answered so far, and which question is in sight.
#[derive(Clone, Default)]
pub struct Answers {
    current: usize,
    /// By the names of their items, so a question that comes and goes leaves the others their answers.
    items: HashMap<String, Answer>,
}

/// What an item asks of its answer.
#[derive(Clone, Debug, Default)]
struct Rule {
    name: String,
    required: bool,
    multiple: bool,
    values: Vec<(String, bool)>,
    input: bool,
}

impl Answers {
    pub fn new() -> Answers {
        Answers::default()
    }

    /// The question in sight, from 0.
    pub fn current(&self) -> usize {
        self.current
    }

    /// Shows another question.
    pub fn go_to(&mut self, index: usize) {
        self.current = index;
    }

    fn at(&mut self, name: &str) -> &mut Answer {
        self.items.entry(name.to_string()).or_default()
    }

    /// The values that go out for an item: its choices in their own order, then what was typed. One answer only
    /// unless it takes several, and then the choice wins.
    fn given(&self, rule: &Rule) -> Vec<String> {
        let Some(answer) = self.items.get(&rule.name).filter(|a| !a.skipped) else { return Vec::new() };
        let mut given: Vec<String> = rule.values.iter().map(|(v, _)| v).filter(|v| answer.chosen.contains(v)).cloned().collect();
        if rule.input && !answer.text.text.trim().is_empty() && (rule.multiple || given.is_empty()) {
            given.push(answer.text.text.clone());
        }
        given
    }

    fn valid(&self, rule: &Rule) -> bool {
        let skipped = self.items.get(&rule.name).is_some_and(|a| a.skipped) && !rule.required;
        skipped || !self.given(rule).is_empty()
    }

    fn choose(&mut self, name: &str, value: &str, multiple: bool) {
        let answer = self.at(name);
        answer.skipped = false;
        if !multiple {
            answer.chosen = vec![value.to_string()];
        } else if let Some(at) = answer.chosen.iter().position(|v| v == value) {
            answer.chosen.remove(at);
        } else {
            answer.chosen.push(value.to_string());
        }
    }

    /// Something was typed: it is the answer now, instead of a choice where there is only one.
    fn typed(&mut self, name: &str, multiple: bool) {
        let answer = self.at(name);
        answer.skipped = false;
        if !multiple && !answer.text.text.is_empty() {
            answer.chosen.clear();
        }
    }

    fn skip(&mut self, name: &str) {
        let answer = self.at(name);
        answer.chosen.clear();
        answer.skipped = true;
    }

    /// Whether the item may be left. If not, it says so from now on.
    fn validate(&mut self, rule: &Rule) -> bool {
        let valid = self.valid(rule);
        self.at(&rule.name).attempted = !valid;
        valid
    }
}

/// `QuestionnaireChoice`.
pub struct QuestionnaireChoice {
    value: String,
    label: String,
    description: Option<String>,
    disabled: bool,
}

impl QuestionnaireChoice {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> QuestionnaireChoice {
        QuestionnaireChoice { value: value.into(), label: label.into(), description: None, disabled: false }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// One question.
pub struct QuestionnaireItem {
    name: String,
    title: String,
    description: Option<String>,
    required: bool,
    multiple: bool,
    choices: Vec<QuestionnaireChoice>,
    input: Option<String>,
}

impl QuestionnaireItem {
    /// `name` is what the answer is kept and handed out by, so no two items share one.
    pub fn new(name: impl Into<String>, title: impl Into<String>) -> QuestionnaireItem {
        QuestionnaireItem {
            name: name.into(),
            title: title.into(),
            description: None,
            required: false,
            multiple: false,
            choices: Vec::new(),
            input: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Can't be skipped.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Takes several answers: check boxes instead of radio buttons.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn choice(mut self, choice: QuestionnaireChoice) -> Self {
        self.choices.push(choice);
        self
    }

    /// `QuestionnaireInput`: an answer in the reader's own words, under the choices.
    pub fn input(mut self, placeholder: impl Into<String>) -> Self {
        self.input = Some(placeholder.into());
        self
    }

    fn rule(&self) -> Rule {
        Rule {
            name: self.name.clone(),
            required: self.required,
            multiple: self.multiple,
            values: self.choices.iter().map(|c| (c.value.clone(), c.disabled)).collect(),
            input: self.input.is_some(),
        }
    }
}

type Access<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut Answers>;
type Submit<S> = Rc<dyn Fn(&mut S, Vec<(String, Vec<String>)>, &mut Tx)>;

/// What every control of the questionnaire works with.
struct Wiring<S> {
    key: String,
    rules: Vec<Rule>,
    shortcuts: Option<Shortcuts>,
    access: Access<S>,
    submit: Option<Submit<S>>,
}

impl<S: 'static> Wiring<S> {
    fn item_key(&self, item: usize) -> String {
        format!("{}-item-{}", self.key, self.rules[item].name)
    }

    /// The control of an answer: a choice, or after them the input.
    fn answer_key(&self, item: usize, answer: usize) -> String {
        format!("{}-answer-{answer}", self.item_key(item))
    }

    fn show(&self, s: &mut S, item: usize, tx: &mut Tx) {
        let answers = (self.access)(s);
        answers.current = item;
        // A field that was left by going on still has the focus in its model, which would win.
        answers.at(&self.rules[item].name).text.focused = false;
        tx.focus(self.item_key(item), false);
    }

    /// Focus on what is wrong: what was typed, else the first control.
    fn refuse(&self, item: usize, tx: &mut Tx) {
        let first = self.rules[item].values.iter().position(|(_, disabled)| !disabled).unwrap_or(self.rules[item].values.len());
        tx.focus(self.answer_key(item, first), true);
    }

    fn previous(&self, s: &mut S, item: usize, tx: &mut Tx) {
        if item > 0 {
            self.show(s, item - 1, tx);
        }
    }

    /// Next, or Submit on the last question.
    fn confirm(&self, s: &mut S, item: usize, tx: &mut Tx) {
        if !(self.access)(s).validate(&self.rules[item]) {
            self.refuse(item, tx);
        } else if item + 1 < self.rules.len() {
            self.show(s, item + 1, tx);
        } else {
            self.finish(s, tx);
        }
    }

    fn skip(&self, s: &mut S, item: usize, tx: &mut Tx) {
        (self.access)(s).skip(&self.rules[item].name);
        self.confirm(s, item, tx);
    }

    /// Hands out the answers, or goes to the first question that lacks one.
    fn finish(&self, s: &mut S, tx: &mut Tx) {
        let answers = (self.access)(s);
        if let Some(item) = (0..self.rules.len()).find(|&i| !answers.validate(&self.rules[i])) {
            answers.current = item;
            return self.refuse(item, tx);
        }
        let given = self.rules.iter().map(|rule| (rule.name.clone(), answers.given(rule))).collect();
        if let Some(submit) = &self.submit {
            submit(s, given, tx);
        }
    }

    /// Moves to the answer before or after `from` (`None`: from the question itself), round the ends. A radio
    /// button is chosen as the focus comes to it.
    fn step(&self, s: &mut S, item: usize, from: Option<usize>, down: bool, tx: &mut Tx) -> bool {
        let rule = &self.rules[item];
        let choices = rule.values.len();
        let mut open: Vec<usize> = (0..choices).filter(|&i| !rule.values[i].1).collect();
        if rule.input {
            open.push(choices);
        }
        let Some(&end) = (if down { open.first() } else { open.last() }) else { return false };
        let next = match from.and_then(|from| open.iter().position(|&i| i == from)) {
            Some(at) => open[(at + if down { 1 } else { open.len() - 1 }) % open.len()],
            None => {
                let chosen = &(self.access)(s).at(&rule.name).chosen;
                open.iter().copied().find(|&i| i < choices && chosen.contains(&rule.values[i].0)).unwrap_or(end)
            }
        };
        let radio = |i: usize| !rule.multiple && i < choices;
        if Some(next) == from {
            return false;
        }
        tx.focus(self.answer_key(item, next), true);
        if radio(next) {
            (self.access)(s).choose(&rule.name, &rule.values[next].0, false);
        }
        true
    }

    /// Keys on one answer.
    fn answer_key_press(&self, s: &mut S, item: usize, answer: usize, key: &KeyEvent, tx: &mut Tx) -> bool {
        let rule = &self.rules[item];
        let typing = answer == rule.values.len();
        let answers = (self.access)(s);
        let filled = if typing {
            !answers.at(&rule.name).text.text.trim().is_empty()
        } else {
            answers.at(&rule.name).chosen.contains(&rule.values[answer].0)
        };
        match key.key {
            // Return doesn't choose, it goes on with what is chosen.
            Key::Enter if key.mods.cmd || key.mods.ctrl || filled => {
                self.confirm(s, item, tx);
                true
            }
            Key::Enter => true,
            Key::Up | Key::Down if !(typing && filled) => self.step(s, item, Some(answer), key.key == Key::Down, tx),
            // Between radio buttons these are Up and Down too; elsewhere they change the question.
            Key::Left | Key::Right if !typing && !rule.multiple => self.step(s, item, Some(answer), key.key == Key::Right, tx),
            _ => false,
        }
    }

    /// Keys anywhere else, or that an answer had no use for.
    fn key_press(&self, s: &mut S, item: usize, key: &KeyEvent, tx: &mut Tx) -> bool {
        let command = key.mods.cmd || key.mods.ctrl;
        match &key.key {
            Key::Enter if command => {
                self.confirm(s, item, tx);
                true
            }
            _ if command || key.mods.alt => false,
            Key::Up | Key::Down => self.step(s, item, None, key.key == Key::Down, tx),
            Key::Left => {
                self.previous(s, item, tx);
                true
            }
            Key::Right => {
                let answers = (self.access)(s);
                if item + 1 < self.rules.len() && answers.valid(&self.rules[item]) {
                    self.show(s, item + 1, tx);
                }
                true
            }
            Key::Text(typed) => {
                let rule = &self.rules[item];
                let Some(shortcuts) = self.shortcuts else { return false };
                let open = rule.values.iter().enumerate().filter(|(_, (_, disabled))| !disabled);
                let hit = open.enumerate().find(|(n, _)| shortcuts.label(*n).is_some_and(|l| l.eq_ignore_ascii_case(typed)));
                let Some((_, (answer, (value, _)))) = hit else { return false };
                (self.access)(s).choose(&rule.name, value, rule.multiple);
                tx.focus(self.answer_key(item, answer), true);
                true
            }
            _ => false,
        }
    }
}

/// A form that asks one question at a time.
pub struct Questionnaire<S> {
    key: String,
    answers: Answers,
    access: Access<S>,
    items: Vec<QuestionnaireItem>,
    shortcuts: Option<Shortcuts>,
    submit: Option<Submit<S>>,
    class: String,
}

impl<S: 'static> Questionnaire<S> {
    /// `answers` is what is drawn, and `access` is where in the state it lives.
    pub fn new(key: impl Into<String>, answers: &Answers, access: impl for<'a> Fn(&'a mut S) -> &'a mut Answers + 'static) -> Self {
        Questionnaire {
            key: key.into(),
            answers: answers.clone(),
            access: Rc::new(access),
            items: Vec::new(),
            shortcuts: None,
            submit: None,
            class: String::new(),
        }
    }

    pub fn item(mut self, item: QuestionnaireItem) -> Self {
        self.items.push(item);
        self
    }

    /// Puts a key on every choice, and lets it pick the choice.
    pub fn shortcuts(mut self, shortcuts: Shortcuts) -> Self {
        self.shortcuts = Some(shortcuts);
        self
    }

    /// Called once every question is answered or skipped, with the answers by the names of their items.
    pub fn on_submit(mut self, f: impl Fn(&mut S, Vec<(String, Vec<String>)>, &mut Tx) + 'static) -> Self {
        self.submit = Some(Rc::new(f));
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([ROOT_CLASSES, &self.class]), theme);
        let total = self.items.len();
        let root = style.apply(col(), theme).key(self.key.clone()).role("form");
        let index = self.answers.current.min(total.saturating_sub(1));
        let wiring = Rc::new(Wiring {
            key: self.key,
            rules: self.items.iter().map(QuestionnaireItem::rule).collect(),
            shortcuts: self.shortcuts,
            access: self.access,
            submit: self.submit,
        });
        let Some(item) = self.items.into_iter().nth(index) else { return root };
        let required = item.required;

        // `text-xs font-medium text-muted-foreground tabular-nums`
        let font = TextStyle { features: "'tnum' 1", ..TextStyle::new(12.0, 500.0).lh(16.0) };
        let progress = text(format!("Question {} of {total}", index + 1)).font(font).color(theme.colors.muted_foreground);
        let progress = progress.live_region(LiveRegion::Polite);

        let act = |f: fn(&Wiring<S>, &mut S, usize, &mut Tx)| {
            let wiring = wiring.clone();
            move |s: &mut S, tx: &mut Tx| f(&wiring, s, index, tx)
        };
        let outline = |label: &str| Button::new(label).variant(ButtonVariant::Outline);
        // `grid grid-cols-[minmax(0,1fr)_auto_auto] gap-2 sm:min-h-9`
        let mut actions = row().w_full().items_center().gap(8.0).min_h(36.0);
        if index > 0 {
            actions = actions.child(outline("Previous").on_press_tx(act(Wiring::previous)).build(theme).key("previous"));
        }
        actions = actions.child(el().grow(1.0));
        if !required {
            actions = actions.child(outline("Skip").on_press_tx(act(Wiring::skip)).build(theme).key("skip"));
        }
        let next = if index + 1 < total { "Next" } else { "Submit" };
        actions = actions.child(Button::new(next).on_press_tx(act(Wiring::confirm)).build(theme).key("next"));

        let question = build_item(item, index, &self.answers, &wiring, theme);
        let root = root.child(progress).child(question).child(actions);
        root.on_key(move |s: &mut S, key, tx| wiring.key_press(s, index, key, tx))
    }
}

fn build_item<S: 'static>(item: QuestionnaireItem, index: usize, answers: &Answers, wiring: &Rc<Wiring<S>>, theme: &Theme) -> El {
    let rule = &wiring.rules[index];
    let answer = answers.items.get(&rule.name).cloned().unwrap_or_default();
    let invalid = answer.attempted && !answers.valid(rule);
    let sm = TextStyle::new(14.0, 400.0).lh(20.0);

    // `text-base font-semibold text-pretty`, `text-sm text-muted-foreground`
    let title = text(item.title.clone()).font(TextStyle::new(16.0, 600.0).lh(24.0)).color(theme.colors.foreground).wrap();
    let mut heading = col().w_full().child(title);
    if let Some(description) = item.description {
        heading = heading.child(text(description).font(sm).color(theme.colors.muted_foreground).wrap());
    }

    let inputs = item.choices.len();
    let mut shortcut = 0;
    let choices = item.choices.into_iter().enumerate().map(|(i, choice)| {
        let label = wiring.shortcuts.filter(|_| !choice.disabled).and_then(|s| {
            shortcut += 1;
            s.label(shortcut - 1)
        });
        let checked = !answer.skipped && answer.chosen.contains(&choice.value);
        let (value, disabled, multiple) = (choice.value.clone(), choice.disabled, item.multiple);
        let el = build_choice(choice, multiple, checked, invalid, label, theme).key(wiring.answer_key(index, i));
        if disabled {
            return el;
        }
        let (press, keys) = (wiring.clone(), wiring.clone());
        el.on_press(move |s: &mut S| (press.access)(s).choose(&press.rules[index].name, &value, multiple))
            .on_key(move |s: &mut S, key, tx| keys.answer_key_press(s, index, i, key, tx))
    });
    // `grid gap-3`. Radio buttons are one stop for Tab, and arrows choose as they move.
    let choices = col().w_full().gap(12.0).children(choices);
    let choices = if item.multiple { choices.role("group") } else { choices.role("radiogroup").focus_group() };
    let mut fields = col().w_full().gap(12.0).child(choices.label(item.title.clone()));
    if let Some(placeholder) = item.input {
        let (edit, change, keys) = (wiring.clone(), wiring.clone(), wiring.clone());
        let multiple = item.multiple;
        // `px-2.5`
        let input =
            Input::new().value(&answer.text).placeholder(placeholder).aria_label(item.title.clone()).class("px-2.5").invalid(invalid);
        let input = input
            .on_edit(rune::edit_access(move |s: &mut S| &mut (edit.access)(s).at(&edit.rules[index].name).text))
            .on_change(move |s: &mut S, _| (change.access)(s).typed(&change.rules[index].name, multiple))
            .build(theme);
        let input = input.on_input_key(move |s: &mut S, key, tx| keys.answer_key_press(s, index, inputs, key, tx));
        fields = fields.child(input.key(wiring.answer_key(index, inputs)));
    }

    // `flex flex-col gap-5`. It takes focus itself when the question changes, but not from Tab.
    let mut question = col().w_full().min_w(0.0).gap(20.0).key(wiring.item_key(index)).role("group").label(item.title);
    question = question.focusable(true).tab_index(-1).child(heading).child(fields);
    if invalid {
        let message = if item.required { "Choose an answer to continue." } else { "Choose an answer or skip this question." };
        let error = text(message).font(sm).color(theme.colors.destructive).wrap();
        question = question.child(error.live_region(LiveRegion::Assertive).role("alert"));
    }
    question
}

fn build_choice(choice: QuestionnaireChoice, multiple: bool, checked: bool, invalid: bool, shortcut: Option<String>, theme: &Theme) -> El {
    let classes = with_state(CHOICE_CLASSES, if checked { "checked" } else { "unchecked" });
    let style = Style::parse(&merge_classes([classes.as_str(), if invalid { "border-destructive" } else { "" }]), theme);
    let nudge = NUDGE[choice.description.is_some() as usize];

    // `size-4 rounded-[4px] border border-input dark:bg-input/30`, `rounded-full` for a radio button
    let colors = &theme.colors;
    let mut indicator = el().size(16.0, 16.0).radius(if multiple { 4.0 } else { 8.0 }).center().offset(0.0, nudge).a11y_hidden();
    // No `transition-*` class: it fills in the frame.
    indicator = indicator.motion(rune::Spring::NONE);
    indicator = if checked {
        // `size-3.5` and `size-2`
        let (glyph, size) = if multiple { (&icons::CHECK, 14.0) } else { (&DOT, 8.0) };
        let mark = icon(glyph, size).color(colors.primary_foreground).transition(Transition::none());
        indicator.fill(colors.primary).border(1.0, colors.primary).child(mark)
    } else {
        let indicator = indicator.border(1.0, colors.input);
        if theme.dark { indicator.fill(colors.input.alpha(colors.input.a * 0.3)) } else { indicator }
    };

    // `flex-1 flex-col gap-1 leading-snug`
    let font = TextStyle::new(14.0, 400.0).lh(14.0 * 1.375);
    let mut label = col().grow(1.0).shrink().min_w(0.0).gap(4.0);
    label = label.child(text(choice.label.clone()).font(font).color(colors.foreground).wrap());
    if let Some(description) = &choice.description {
        label = label.child(text(description.clone()).font(font).color(colors.muted_foreground).wrap());
    }

    // `transition-colors`
    let mut el = style.apply(row(), theme).w_full().motion(motion::TRANSITION).child(indicator).child(label);
    if let Some(shortcut) = shortcut {
        let chip = Style::parse(SHORTCUT_CLASSES, theme);
        let key = text(shortcut).font(chip.text_style()).color(chip.resolved_text_color(theme));
        el = el.child(chip.apply(row(), theme).offset(0.0, nudge).a11y_hidden().child(key));
    }
    if let (Some(width), Some(color)) = (style.focus.ring_width, style.focus.ring_color) {
        el = el.focus_ring(width, 0.0, color);
    }
    let name = match choice.description {
        Some(description) => format!("{}, {description}", choice.label),
        None => choice.label,
    };
    el = el.role(if multiple { "checkbox" } else { "radio" }).label(name).checked(checked).invalid(invalid);
    if !multiple {
        el = el.focus_selected(checked);
    }
    if choice.disabled {
        // `data-disabled:opacity-50`
        return el.disabled(true).layer_opacity(0.5);
    }
    if let Some(hover) = style.hover_background_over(colors.background) {
        el = motion::hover_transition(el).hover(hover);
    }
    el.focusable(true).cursor(Cursor::Pointer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(required: bool, multiple: bool) -> Rule {
        let values = vec![("a".to_string(), false), ("b".to_string(), false)];
        Rule { name: "q".into(), required, multiple, values, input: true }
    }

    #[test]
    fn one_answer_replaces_the_other_and_several_add_up() {
        let mut answers = Answers::new();
        answers.choose("q", "b", false);
        answers.choose("q", "a", false);
        assert_eq!(answers.given(&rule(false, false)), ["a"]);
        // Typing takes over from the choice, and a choice from what was typed.
        answers.at("q").text = TextEdit::new("mine");
        answers.typed("q", false);
        assert_eq!(answers.given(&rule(false, false)), ["mine"]);
        answers.choose("q", "b", false);
        assert_eq!(answers.given(&rule(false, false)), ["b"]);

        let mut answers = Answers::new();
        for value in ["b", "a"] {
            answers.choose("q", value, true);
        }
        answers.at("q").text = TextEdit::new("mine");
        answers.typed("q", true);
        assert_eq!(answers.given(&rule(false, true)), ["a", "b", "mine"]);
        answers.choose("q", "a", true);
        assert_eq!(answers.given(&rule(false, true)), ["b", "mine"]);
    }

    #[test]
    fn only_a_question_that_is_not_required_can_be_skipped() {
        let mut answers = Answers::new();
        assert!(!answers.validate(&rule(false, false)));
        answers.skip("q");
        assert!(answers.validate(&rule(false, false)));
        assert!(!answers.validate(&rule(true, false)));
        // Answering after all takes the skip back.
        answers.choose("q", "a", false);
        assert_eq!(answers.given(&rule(true, false)), ["a"]);
        // Blanks are no answer.
        let mut answers = Answers::new();
        answers.at("q").text = TextEdit::new("  ");
        assert!(!answers.validate(&rule(false, false)));
    }

    #[test]
    fn shortcuts_end_with_their_keys() {
        assert_eq!(Shortcuts::Letters.label(0).as_deref(), Some("A"));
        assert_eq!(Shortcuts::Letters.label(26), None);
        assert_eq!(Shortcuts::Numbers.label(8).as_deref(), Some("9"));
        assert_eq!(Shortcuts::Numbers.label(9), None);
    }

    #[test]
    fn metrics_match_the_style() {
        let theme = Theme::light();
        let s = Style::parse(&with_state(CHOICE_CLASSES, "checked"), &theme);
        assert_eq!((s.gap, s.background), (Some(12.0), Some(theme.colors.muted)));
        assert_eq!(s.padding, [Some(14.0), Some(16.0), Some(14.0), Some(16.0)]);
        assert_eq!(s.hover_background_over(theme.colors.background), None);
    }

    #[test]
    fn builds_every_state_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for multiple in [false, true] {
                for current in 0..2 {
                    let mut answers = Answers::new();
                    answers.go_to(current);
                    answers.validate(&rule(true, multiple));
                    answers.choose("other", "a", multiple);
                    let item = |name: &str| {
                        let item = QuestionnaireItem::new(name, "Which?").description("One").required(true).multiple(multiple);
                        let item = item.choice(QuestionnaireChoice::new("a", "A").description("first"));
                        item.choice(QuestionnaireChoice::new("b", "B").disabled(true)).input("Other")
                    };
                    let form = Questionnaire::new("q", &answers, |s: &mut Answers| s).shortcuts(Shortcuts::Letters);
                    let _ = form.item(item("q")).item(item("other")).on_submit(|_, _, _| {}).build(&theme);
                }
            }
        }
    }

    #[derive(Default)]
    struct App {
        answers: Answers,
        /// Leaves the first question out.
        short: bool,
        given: Vec<(String, Vec<String>)>,
    }

    fn view(app: &App, _: &mut rune::Cx<App>) -> El {
        let item = |name: &str| {
            let item = QuestionnaireItem::new(name, name).choice(QuestionnaireChoice::new("a", "A"));
            item.choice(QuestionnaireChoice::new("b", "B")).choice(QuestionnaireChoice::new("c", "C"))
        };
        let form = Questionnaire::new("q", &app.answers, |s: &mut App| &mut s.answers).shortcuts(Shortcuts::Letters);
        let form = if app.short { form } else { form.item(item("one").required(true).input("Other")) };
        form.item(item("two").multiple(true)).on_submit(|s, given, _| s.given = given).build(&Theme::light())
    }

    #[test]
    fn the_keyboard_alone_fills_it_in() {
        let mut rt = rune::Runtime::new(App::default(), view, (400.0, 600.0), rune::Env::new(false, 1.0));
        let press = |rt: &mut rune::Runtime<App>, key: Key, cmd: bool| {
            rt.key(KeyEvent { key, mods: rune::Mods { cmd, ..Default::default() } });
            for _ in 0..4 {
                rt.frame(0.5);
            }
        };
        let letter = |l: &str| Key::Text(l.to_string());
        rt.frame(0.5);
        // Onto the first choice, and on without an answer: it stays and says why.
        press(&mut rt, Key::Tab, false);
        press(&mut rt, Key::Enter, true);
        assert_eq!((rt.state.answers.current, rt.state.answers.items["one"].attempted), (0, true));
        // The arrows choose; from the last choice down is the field, where letters are text.
        press(&mut rt, letter("b"), false);
        assert_eq!(rt.state.answers.items["one"].chosen, ["b"]);
        press(&mut rt, Key::Down, false);
        assert_eq!(rt.state.answers.items["one"].chosen, ["c"]);
        press(&mut rt, Key::Down, false);
        press(&mut rt, letter("a"), false);
        assert_eq!((rt.state.answers.items["one"].text.text.as_str(), rt.state.answers.items["one"].chosen.len()), ("a", 0));
        // Return goes on; Left comes back, and Right goes on again now that there is an answer.
        press(&mut rt, Key::Enter, false);
        assert_eq!(rt.state.answers.current, 1);
        press(&mut rt, Key::Left, false);
        assert_eq!(rt.state.answers.current, 0);
        press(&mut rt, Key::Right, false);
        assert_eq!(rt.state.answers.current, 1);
        // Several choices, and Return on a chosen one hands it all in.
        press(&mut rt, letter("c"), false);
        press(&mut rt, letter("a"), false);
        press(&mut rt, Key::Enter, false);
        let given = [("one".to_string(), vec!["a".to_string()]), ("two".to_string(), vec!["a".to_string(), "c".to_string()])];
        assert_eq!(rt.state.given, given);
        // Without the first question the second keeps its own answers.
        rt.update(|s, _| s.short = true);
        rt.frame(0.5);
        press(&mut rt, Key::Enter, true);
        assert_eq!(rt.state.given, given[1..]);
    }
}
