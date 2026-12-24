//! What a chat is made of: marker, bubble, message, attachment, message scroller; and what an agent shows:
//! trace, code block, questionnaire.

use rune::{El, TextStyle, col, row, text};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::icons::{ARROW_RIGHT, CIRCLE_ALERT, CIRCLE_CHECK, FILE_CODE, FILE_TEXT, GIT_COMMIT_HORIZONTAL, GLOBE, HEART, X};
use shadcn_ui_rs::theme::Theme;

use crate::menus::page;
use crate::{State as App, section_title};

pub struct State {
    pub answers: QuestionnaireAnswers,
    pub open: bool,
    pub copied: bool,
    pub at_end: bool,
}

impl Default for State {
    fn default() -> Self {
        let mut answers = QuestionnaireAnswers::new();
        answers.go_to(1);
        State { answers, open: true, copied: false, at_end: false }
    }
}

fn heading(theme: &Theme, title: &str) -> El {
    text(title).font(TextStyle::new(28.0, 600.0).lh(34.0)).color(theme.colors.foreground)
}

fn group(theme: &Theme, title: &str, content: El) -> El {
    col().w_full().gap(8.0).child(section_title(title, theme)).child(content)
}

fn markers(theme: &Theme) -> El {
    let separator = Marker::new("Today").variant(MarkerVariant::Separator);
    let border = Marker::new("Context compacted").variant(MarkerVariant::Border).icon(&FILE_TEXT);
    col()
        .w_full()
        .gap(16.0)
        .child(Marker::new("Switched to main").icon(&GIT_COMMIT_HORIZONTAL).build(theme))
        .child(separator.build(theme))
        .child(border.build(theme))
}

fn bubbles(theme: &Theme) -> El {
    let mut bubbles = col().w_full().gap(12.0);
    for (variant, label) in [
        (BubbleVariant::Default, "Default: the reader's own words"),
        (BubbleVariant::Secondary, "Secondary"),
        (BubbleVariant::Muted, "Muted"),
        (BubbleVariant::Tinted, "Tinted"),
        (BubbleVariant::Outline, "Outline"),
        (BubbleVariant::Destructive, "Destructive"),
    ] {
        bubbles = bubbles.child(Bubble::new().variant(variant).content(BubbleContent::new(label)).build(theme));
    }
    let heart = rune::icon(&HEART, 14.0).color(theme.colors.foreground);
    let liked = Bubble::new().variant(BubbleVariant::Muted).content(BubbleContent::new("A bubble with a reaction under its end"));
    let liked = liked.reactions(BubbleReactions::new("Liked").child(heart)).build(theme);
    let ghost =
        Bubble::new().variant(BubbleVariant::Ghost).content(BubbleContent::new("Ghost takes the whole width, without a bubble around it."));
    bubbles.child(liked).child(ghost.build(theme))
}

fn messages(theme: &Theme) -> El {
    let avatar = |name: &str| Avatar::new().child(AvatarFallback::new(name).build(theme)).build(theme);
    let bubble = |variant, label: &str| Bubble::new().variant(variant).content(BubbleContent::new(label));
    let them = Message::new().avatar(avatar("CN")).header("shadcn");
    let them = them.bubble(bubble(BubbleVariant::Muted, "Did you see the new components? There are eight of them.")).footer("Read 10:42");
    let me = Message::new().align(MessageAlign::End).avatar(avatar("ME")).bubble(bubble(BubbleVariant::Default, "Porting them now."));
    MessageGroup::new().child(them.build(theme)).child(me.footer("Delivered").build(theme)).build(theme)
}

fn attachments(theme: &Theme) -> El {
    let file = |title: &str, description: &str| Attachment::new(title).description(description).media(AttachmentMedia::icon(&FILE_TEXT));
    let remove = || attachment_action(&X, "Remove").on_press(|_: &mut App| {});
    let failed = file("scan.pdf", "Upload failed").state(AttachmentState::Error).action(remove());
    let sizes = row().w_full().gap(8.0).child(file("small.txt", "2 KB").size(AttachmentSize::Sm).build(theme));
    let sizes = sizes.child(Attachment::new("tiny.txt").media(AttachmentMedia::icon(&FILE_TEXT)).size(AttachmentSize::Xs).build(theme));
    let tall = |title: &str| file(title, "PDF · 1 MB").orientation(AttachmentOrientation::Vertical).build(theme);
    col()
        .w_full()
        .gap(12.0)
        .child(file("report-2026.pdf", "PDF · 2.4 MB").action(remove()).build(theme))
        .child(failed.build(theme))
        .child(sizes)
        .child(AttachmentGroup::new().child(tall("one.pdf")).child(tall("two.pdf")).build(theme))
}

pub fn chat_section(theme: &Theme) -> El {
    col()
        .w_full()
        .gap(18.0)
        .child(heading(theme, "Chat"))
        .child(group(theme, "marker", markers(theme)))
        .child(group(theme, "bubble", bubbles(theme)))
        .child(group(theme, "message", messages(theme)))
        .child(group(theme, "attachment", attachments(theme)))
}

fn trace(theme: &Theme, state: &State) -> El {
    let error = "ERR_OUTDATED_LOCKFILE  Cannot install because the lockfile is not up to date with package.json";
    let output = CodeBlock::new(CodeBlockContent::new(error).wrap(true)).size(CodeBlockSize::Sm).variant(CodeBlockVariant::Destructive);
    let failed = TraceLine::new("Failed to run pnpm install").icon(&CIRCLE_ALERT).status(TraceStatus::Error);
    let failed = TraceCollapsible::new(failed).open(state.open).on_open_change(|s: &mut App, open| s.chat.open = open);
    Trace::new()
        .child(TraceLine::new("Thought for 5s").icon(&CIRCLE_CHECK).build(theme))
        .child(TraceLine::new("Ran git diff --stat").icon(&CIRCLE_CHECK).description("0.9s").build(theme))
        .child(failed.child(output.build(theme)).build(theme))
        .child(TraceLine::new("Continuous integration").icon(&GLOBE).end_icon(&ARROW_RIGHT).build(theme))
        .child(TraceLine::new("Write the answer").icon(&FILE_TEXT).status(TraceStatus::Pending).build(theme))
        .build(theme)
}

fn code_blocks(theme: &Theme, state: &State) -> El {
    let lines = [
        ("fn main() {", CodeBlockLineVariant::Default),
        ("    let name = \"shadcn\";", CodeBlockLineVariant::Removed),
        ("    let name = \"Rune\";", CodeBlockLineVariant::Added),
        ("", CodeBlockLineVariant::Default),
        ("    println!(\"Hello, {name}\");", CodeBlockLineVariant::Highlighted),
        ("}", CodeBlockLineVariant::Default),
    ];
    let lines = lines.map(|(code, variant)| CodeBlockLine::new(code).variant(variant));
    let copy = || CodeBlockCopyButton::new("cargo run", state.copied, |s: &mut App, _| s.chat.copied = true);
    let full = CodeBlock::new(CodeBlockContent::lines(lines).line_numbers(true)).title("src/main.rs").icon(&FILE_CODE).copy_button(copy());
    let command = CodeBlock::new(CodeBlockContent::new("cargo add shadcn-ui-rs")).size(CodeBlockSize::Sm).copy_button(copy());
    let plain = CodeBlock::new(CodeBlockContent::new("cargo run -p gallery\ncargo test")).variant(CodeBlockVariant::Default);
    col().w_full().gap(12.0).child(full.build(theme)).child(command.build(theme)).child(plain.build(theme))
}

fn questionnaire(theme: &Theme, state: &State) -> El {
    let size = QuestionnaireItem::new("size", "How large is the team?").choice(QuestionnaireChoice::new("one", "Just me"));
    let stack = QuestionnaireItem::new("stack", "Which parts should be ported first?")
        .description("Pick as many as you like.")
        .multiple(true)
        .choice(QuestionnaireChoice::new("forms", "Forms"))
        .choice(QuestionnaireChoice::new("chat", "Chat").description("Bubbles, markers and attachments"))
        .input("Something else");
    let theming = QuestionnaireItem::new("theme", "Which theme?").choice(QuestionnaireChoice::new("dark", "Dark"));
    Questionnaire::new("questions", &state.answers, |s: &mut App| &mut s.chat.answers)
        .shortcuts(QuestionnaireShortcuts::Letters)
        .item(size)
        .item(stack)
        .item(theming)
        .build(theme)
}

pub fn agent_section(theme: &Theme, state: &State) -> El {
    col()
        .w_full()
        .gap(18.0)
        .child(heading(theme, "Agent"))
        .child(group(theme, "trace", trace(theme, state)))
        .child(group(theme, "code block", code_blocks(theme, state)))
        .child(group(theme, "questionnaire", questionnaire(theme, state)))
}

pub fn scroller_section(theme: &Theme, state: &State) -> El {
    let mut scroller = MessageScroller::new("scroller").class("h-[300px] w-[360px] rounded-md border").content_class("p-4 gap-4");
    scroller = scroller.at_end(state.at_end).on_at_end(|s: &mut App, at_end| s.chat.at_end = at_end);
    for i in 1..=12 {
        let mine = i % 2 == 0;
        let (align, variant) = if mine { (MessageAlign::End, BubbleVariant::Default) } else { (MessageAlign::Start, BubbleVariant::Muted) };
        let bubble = Bubble::new().variant(variant).content(BubbleContent::new(format!("Message number {i}")));
        scroller = scroller.item(i.to_string(), Message::new().align(align).bubble(bubble).build(theme));
    }
    page(theme, "Message scroller", "Open at its start, with the button that goes to the end.").child(scroller.build(theme))
}
