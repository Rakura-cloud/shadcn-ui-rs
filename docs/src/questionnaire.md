A multi-step questionnaire with single-choice, multiple-choice, freeform, and skippable questions.

## Usage

Keep a `QuestionnaireAnswers` in your state, and tell the questionnaire where it is. It shows one question at a time, checks each answer, and hands them all to `on_submit`: for every question its name and the values that were picked or typed.

The arrow keys move between answers and questions, and Return goes on. Give every question its own name: answers are kept by it, so you can leave a question out depending on an earlier answer.

```rust
use shadcn_ui_rs::components::{Questionnaire, QuestionnaireChoice, QuestionnaireItem};

let form = Questionnaire::new("start", &state.answers, |s: &mut State| &mut s.answers)
    .item(
        QuestionnaireItem::new("role", "What do you do?")
            .description("It changes which examples you see first.")
            .required(true)
            .choice(QuestionnaireChoice::new("design", "Design"))
            .choice(QuestionnaireChoice::new("engineering", "Engineering"))
            .input("Something else"),
    )
    .item(
        QuestionnaireItem::new("parts", "Which parts do you need?")
            .description("Pick as many as you like.")
            .multiple(true)
            .choice(QuestionnaireChoice::new("forms", "Forms").description("Inputs, selects and validation"))
            .choice(QuestionnaireChoice::new("chat", "Chat").description("Bubbles, markers and attachments")),
    )
    .on_submit(|s: &mut State, answers, _| {
        s.value = answers.iter().map(|(name, given)| format!("{name}: {}", given.join(", "))).collect::<Vec<_>>().join(". ");
    });
col()
    .w_full()
    .max_w(400.0)
    .gap(16.0)
    .child(form.build(theme))
    .child(text(state.value.clone()).color(theme.colors.muted_foreground).wrap())
```

## Examples

### Shortcuts

`shortcuts` puts a letter or a number on every choice, and that key picks it.

```rust
use shadcn_ui_rs::components::{Questionnaire, QuestionnaireChoice, QuestionnaireItem, QuestionnaireShortcuts};

Questionnaire::new("shortcuts", &state.answers, |s: &mut State| &mut s.answers)
    .class("max-w-sm")
    .shortcuts(QuestionnaireShortcuts::Letters)
    .item(
        QuestionnaireItem::new("deploy", "Deploy to production?")
            .required(true)
            .choice(QuestionnaireChoice::new("yes", "Yes, now"))
            .choice(QuestionnaireChoice::new("later", "Later today"))
            .choice(QuestionnaireChoice::new("no", "No")),
    )
    .on_submit(|s: &mut State, _, _| s.answers = Default::default())
    .build(theme)
```

### Free text

A question can have no choices at all. One that isn't required can be skipped.

```rust
use shadcn_ui_rs::components::{Questionnaire, QuestionnaireItem};

Questionnaire::new("words", &state.answers, |s: &mut State| &mut s.answers)
    .class("max-w-sm")
    .item(QuestionnaireItem::new("name", "What is the project called?").required(true).input("Name"))
    .item(QuestionnaireItem::new("notes", "Anything else we should know?").input("Notes"))
    .on_submit(|s: &mut State, _, _| s.answers = Default::default())
    .build(theme)
```
