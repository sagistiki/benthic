//! The text field, driven as a page drives it. Moved from Noctiluca (`techno-viz/src/ui/rtl.rs`).

use egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Response, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use photophore::text::{TextField, TextStyle, install_fonts};

struct Page {
    ctx: Context,
    text: String,
    multiline: bool,
    time: f64,
    last: Option<Response>,
}

impl Page {
    fn new(text: &str, multiline: bool) -> Page {
        let ctx = Context::default();
        install_fonts(&ctx);
        Page {
            ctx,
            text: text.to_string(),
            multiline,
            time: 0.0,
            last: None,
        }
    }

    fn frame(&mut self, events: Vec<Event>) -> Response {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
            events,
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let (text, multiline) = (&mut self.text, self.multiline);
        let mut got = None;
        let mut out = self.ctx.run_ui(input, |ui| {
            ui.add_space(20.0);
            let field = if multiline {
                TextField::multiline(text)
            } else {
                TextField::singleline(text)
            };
            got = Some(ui.add(field.id_salt("the field").desired_width(200.0)));
            ui.add_space(20.0);
            let _ = ui.button("Elsewhere");
        });
        out.textures_delta.clear();
        self.last = got.clone();
        got.expect("the field was drawn")
    }

    fn click(&mut self, at: Pos2) -> Response {
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.frame(vec![])
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) -> Response {
        let event = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        self.frame(vec![Event::ModifiersChanged(modifiers), event(true)]);
        self.frame(vec![event(false), Event::ModifiersChanged(Modifiers::NONE)])
    }

    fn type_(&mut self, letters: &str) -> Response {
        self.frame(vec![Event::Text(letters.into())])
    }

    fn rect(&mut self) -> Rect {
        self.frame(vec![]).rect
    }

    /// The height of a row of Body text.
    fn row(&self) -> f32 {
        self.ctx
            .fonts_mut(|f| f.row_height(&TextStyle::Body.font_id()))
    }
}

const NONE: Modifiers = Modifiers::NONE;

#[test]
fn a_click_puts_the_cursor_in_and_what_is_typed_goes_where_it_is() {
    let mut p = Page::new("", false);
    let rect = p.rect();
    assert!(!p.ctx.egui_wants_keyboard_input());
    p.click(rect.center());
    assert!(
        p.ctx.egui_wants_keyboard_input(),
        "the cursor is in the field"
    );
    let r = p.type_("שלום");
    assert!(r.changed());
    assert_eq!(p.text, "שלום");
    // The next letters go on at the text's end, which for Hebrew is its left.
    p.type_(" עולם");
    assert_eq!(p.text, "שלום עולם");
    // A frame with nothing typed changes nothing and says so.
    assert!(!p.frame(vec![]).changed());
    // Backspace takes the last letter typed.
    p.key(Key::Backspace, NONE);
    assert_eq!(p.text, "שלום עול");
    // ⌘A and a letter: the whole of it replaced.
    p.key(Key::A, Modifiers::COMMAND);
    p.type_("X");
    assert_eq!(p.text, "X");
    // A click elsewhere takes the cursor out.
    p.click(pos2(30.0, rect.bottom() + 30.0));
    assert!(!p.ctx.egui_wants_keyboard_input());
    p.type_("Z");
    assert_eq!(
        p.text, "X",
        "typing with the cursor elsewhere does not reach the field"
    );
}

#[test]
fn in_a_hebrew_line_a_click_at_the_right_is_the_lines_start_and_left_is_onwards() {
    let mut p = Page::new("אבגד", false);
    let rect = p.rect();
    // The line stands at the field's right: a click at its right end is before its first letter.
    p.click(pos2(rect.right() - 15.0, rect.center().y));
    p.type_("1");
    assert_eq!(p.text, "1אבגד");
    // ⌘ and the left arrow: the line's left end, which is its end.
    p.key(Key::ArrowLeft, Modifiers::COMMAND);
    p.type_("2");
    assert_eq!(p.text, "1אבגד2");
    // The right arrow goes back through the text, in Hebrew.
    let mut p = Page::new("אבגד", false);
    let rect = p.rect();
    p.click(pos2(rect.right() - 15.0, rect.center().y));
    p.key(Key::ArrowLeft, NONE);
    p.key(Key::ArrowLeft, NONE);
    p.type_("ה");
    assert_eq!(p.text, "אבהגד", "two steps to the left are two letters on");
    p.key(Key::ArrowRight, NONE);
    p.key(Key::ArrowRight, NONE);
    p.type_("ו");
    assert_eq!(p.text, "אובהגד", "and to the right, back");
    // A Latin line is as it always was: a click at its left is its start.
    let mut p = Page::new("abcd", false);
    let rect = p.rect();
    p.click(pos2(rect.left() + 15.0, rect.center().y));
    p.type_("1");
    assert_eq!(p.text, "1abcd");
    p.key(Key::ArrowRight, NONE);
    p.type_("2");
    assert_eq!(p.text, "1a2bcd");
}

#[test]
fn shift_selects_and_what_is_selected_is_cut_copied_and_pasted_over() {
    let mut p = Page::new("abc שלום", false);
    let rect = p.rect();
    p.click(rect.center());
    p.key(Key::A, Modifiers::COMMAND);
    p.frame(vec![Event::Paste("טקסט\tחדש\nכאן".into())]);
    assert_eq!(
        p.text, "טקסט חדש כאן",
        "a tab and a line break pasted into one line are spaces"
    );
    // Shift and Home from the end: everything back to the line's start is selected; Cut takes it.
    p.key(Key::End, NONE);
    p.key(Key::Home, Modifiers::SHIFT);
    p.frame(vec![Event::Cut]);
    assert_eq!(p.text, "");
    // Enter in a field of one line is "done": the cursor leaves it.
    p.type_("a");
    p.key(Key::Enter, NONE);
    assert!(!p.ctx.egui_wants_keyboard_input());
    assert_eq!(p.text, "a");
}

#[test]
fn a_field_of_several_lines_takes_enter_and_the_arrows_go_up_and_down() {
    let mut p = Page::new("", true);
    let rect = p.rect();
    p.click(rect.center());
    p.type_("אב");
    p.key(Key::Enter, NONE);
    p.type_("cd");
    assert_eq!(p.text, "אב\ncd");
    assert!(
        p.ctx.egui_wants_keyboard_input(),
        "Enter is a new line, and the cursor stays"
    );
    // Up from the end of "cd" (at the field's left) is the nearest place of the Hebrew line above, which
    // stands at the field's right: its end, the left of it.
    p.key(Key::ArrowUp, NONE);
    p.type_("X");
    assert_eq!(p.text, "אבX\ncd");
    // Down again, and on past the last line: the text's end.
    p.key(Key::ArrowDown, NONE);
    p.key(Key::ArrowDown, NONE);
    p.type_("Y");
    assert_eq!(p.text, "אבX\ncdY");
    // From a line's last place the arrow goes on to the next line's start, by how the line is read.
    p.key(Key::A, Modifiers::COMMAND);
    p.type_("ab");
    p.key(Key::Enter, NONE);
    p.type_("cd");
    p.key(Key::ArrowUp, NONE);
    p.key(Key::End, NONE);
    p.key(Key::ArrowRight, NONE);
    p.type_("!");
    assert_eq!(p.text, "ab\n!cd");
}

#[test]
fn a_click_at_the_end_of_a_mixed_line_is_the_lines_end_on_that_side() {
    // A Hebrew line that starts with a time: its right end is its start.
    let mut p = Page::new("23:00 פתיחת", false);
    let rect = p.rect();
    p.click(pos2(rect.right() - 15.0, rect.center().y));
    p.type_("X");
    assert_eq!(p.text, "X23:00 פתיחת");
    // A Latin line that ends in Hebrew: its right end is its end.
    let mut p = Page::new("DJ סגי", false);
    let rect = p.rect();
    p.click(pos2(rect.right() - 15.0, rect.center().y));
    p.type_("!");
    assert_eq!(p.text, "DJ סגי!");
    // A Hebrew line that ends in a number: the empty part to its left is its end.
    let mut p = Page::new("מסיבה 2026", false);
    let rect = p.rect();
    p.click(pos2(rect.left() + 15.0, rect.center().y));
    p.type_("א");
    assert_eq!(p.text, "מסיבה 2026א");
    // And ⌘ with the right arrow in the first is the same place as the click there.
    let mut p = Page::new("23:00 פתיחת", false);
    let rect = p.rect();
    p.click(rect.center());
    p.key(Key::ArrowRight, Modifiers::COMMAND);
    p.type_("X");
    assert_eq!(p.text, "X23:00 פתיחת");
}

#[test]
fn a_slip_in_a_field_is_undone_in_the_field() {
    let mut p = Page::new("play after the drop", true);
    let rect = p.rect();
    p.click(rect.center());
    p.key(Key::A, Modifiers::COMMAND);
    p.type_("x");
    assert_eq!(p.text, "x");
    p.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(p.text, "play after the drop", "⌘Z brings the note back");
    // And forwards again, and back; a word typed is one step.
    p.key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(p.text, "x");
    p.key(Key::Z, Modifiers::COMMAND);
    p.key(Key::End, NONE);
    for letter in [" ", "n", "o", "w"] {
        p.type_(letter);
    }
    assert_eq!(p.text, "play after the drop now");
    p.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(p.text, "play after the drop ");
    // Nothing left to undo: nothing happens.
    for _ in 0..5 {
        p.key(Key::Z, Modifiers::COMMAND);
    }
    assert_eq!(p.text, "play after the drop");
}

#[test]
fn a_long_line_in_a_field_of_several_wraps_and_a_click_on_its_second_row_is_there() {
    let mut empty = Page::new("", true);
    let row = empty.row();
    // (An empty field of several lines shows four rows; what is left of its height is its padding.)
    let pad = (empty.rect().height() - 4.0 * row) / 2.0;
    let mut p = Page::new(&"word ".repeat(30), true);
    let rect = p.rect();
    assert!(
        rect.height() > row * 5.0,
        "the field grew to show the rows: {rect:?}"
    );
    p.click(pos2(rect.left() + 15.0, rect.top() + pad + row * 1.5));
    p.type_("X");
    let at = p.text.find('X').expect("typed");
    assert!(
        at >= 20 && at.is_multiple_of(5),
        "the second row starts at a word some way in: {at}"
    );
    // Hebrew: the second row's start is at its right.
    let mut p = Page::new(&"מילה ".repeat(30), true);
    let rect = p.rect();
    p.click(pos2(rect.right() - 15.0, rect.top() + pad + row * 1.5));
    p.type_("X");
    let at = p.text.chars().position(|c| c == 'X').expect("typed");
    assert!(at >= 20 && at.is_multiple_of(5), "{at}");
    // The arrows go through a wrap: from the text's start, leftwards, to its end, every place once.
    let mut p = Page::new(&"מילה ".repeat(12), true);
    let rect = p.rect();
    p.click(pos2(rect.right() - 15.0, rect.top() + pad + row * 0.5));
    for _ in 0..60 {
        p.key(Key::ArrowLeft, NONE);
    }
    p.type_("X");
    assert!(
        p.text.ends_with('X'),
        "sixty steps on from the start of sixty letters is the end"
    );
    // A field of one line does not wrap: it is the Well's 44 points.
    let mut p = Page::new(&"word ".repeat(30), false);
    assert_eq!(p.rect().height(), 44.0);
}

#[test]
fn a_field_is_as_tall_as_a_button_and_forgets_its_selection_when_the_cursor_leaves() {
    let mut p = Page::new("abc", false);
    let rect = p.rect();
    assert!(rect.height() >= 26.0, "{rect:?}");
    p.click(rect.center());
    p.key(Key::A, Modifiers::COMMAND);
    p.click(pos2(30.0, rect.bottom() + 30.0));
    // The cursor comes back by the keyboard (Tab, or a page asking): it stands at the end and nothing is selected.
    p.last.clone().expect("drawn").request_focus();
    p.frame(vec![]);
    p.type_("Z");
    assert_eq!(p.text, "abcZ");
}

#[test]
fn odd_texts_and_small_fields_do_not_fall_over() {
    let long = "א".repeat(5000);
    let lines = "line\n".repeat(300);
    for text in [
        "",
        "\n\n\n",
        "\u{5b8}\u{5b8}\u{5b8}",
        "\u{200F}",
        long.as_str(),
        lines.as_str(),
        "😀👨‍👩‍👧",
        "(א) [b] {ג}",
    ] {
        for multiline in [false, true] {
            let mut p = Page::new(text, multiline);
            let rect = p.rect();
            p.click(rect.center());
            for key in [
                Key::ArrowLeft,
                Key::ArrowRight,
                Key::ArrowUp,
                Key::ArrowDown,
                Key::Home,
                Key::End,
                Key::Delete,
                Key::Backspace,
            ] {
                p.key(key, NONE);
                p.key(key, Modifiers::SHIFT);
                p.key(key, Modifiers::ALT);
                p.key(key, Modifiers::COMMAND);
            }
            p.click(rect.left_top());
            p.click(rect.right_bottom() - vec2(1.0, 1.0));
            p.type_("x");
        }
    }
}

#[test]
fn a_single_line_field_takes_no_new_line() {
    let mut p = Page::new("", false);
    let rect = p.rect();
    p.click(rect.center());
    p.frame(vec![Event::Paste("one\ntwo\tthree".into())]);
    assert_eq!(p.text, "one two three");
    // A line break typed is a space too.
    p.frame(vec![Event::Text("\n".into())]);
    assert_eq!(p.text, "one two three ");
    p.frame(vec![Event::Paste("a\r\nb".into())]);
    assert_eq!(p.text, "one two three a b");
}

#[test]
fn the_field_says_what_it_is() {
    let mut text = String::from("שלום");
    let harness = Harness::new_ui(|ui| {
        ui.add(TextField::singleline(&mut text).label("Show name"));
    });
    let node = harness.get_by_label("Show name");
    assert_eq!(
        node.accesskit_node().role(),
        egui::accesskit::Role::TextInput
    );
    assert_eq!(node.value().as_deref(), Some("שלום"));
}

#[test]
fn a_single_line_field_shows_a_line_break_it_was_given_as_a_space() {
    let mut p = Page::new("a\nb", false);
    let rect = p.rect();
    assert_eq!(rect.height(), 44.0);
    // a click at the right of a Latin line is its end: after the b, not after the a
    p.click(pos2(rect.right() - 15.0, rect.center().y));
    p.type_("c");
    assert_eq!(p.text, "a bc");
}

#[test]
fn other_line_separators_are_spaces_in_one_line() {
    let pasted = "a\u{2028}b\u{2029}c\u{85}d\u{0B}e\u{0C}f";
    let mut p = Page::new("", false);
    let rect = p.rect();
    p.click(rect.center());
    p.frame(vec![Event::Paste(pasted.into())]);
    assert_eq!(p.text, "a b c d e f");
    let mut p = Page::new("", true);
    let rect = p.rect();
    p.click(rect.center());
    p.frame(vec![Event::Paste(pasted.into())]);
    assert_eq!(p.text, "a\nb\nc\nd\ne\nf");
}
