//! Rows, columns and wrapping rows: where each child is put.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use egui::{Color32, Context, Id, RawInput, Rect, Ui, UiBuilder, Vec2, pos2, vec2};
use photophore::layout::{Align, Column, Item, Justify, Piece, Row, Space, Spacer, Stack};
use photophore::text::{Text, install_fonts};
use photophore::theme::{Direction, Theme};

type Seen = Rc<RefCell<Vec<(&'static str, Rect)>>>;

/// A piece of a fixed size that notes where it was shown, and paints itself there.
struct Block {
    name: &'static str,
    size: Vec2,
    item: Item,
    seen: Seen,
}

impl Piece for Block {
    fn measure(&mut self, _ui: &Ui, _id: Id, _max: Vec2) -> Vec2 {
        self.size
    }
    fn show(&mut self, ui: &mut Ui, _id: Id, rect: Rect) {
        self.seen.borrow_mut().push((self.name, rect));
        ui.painter().rect_filled(rect, 0.0, Color32::WHITE);
    }
    fn item(&self) -> Item {
        self.item
    }
}

fn block(seen: &Seen, name: &'static str, w: f32, h: f32) -> Block {
    Block {
        name,
        size: vec2(w, h),
        item: Item::default(),
        seen: seen.clone(),
    }
}

fn context(direction: Direction) -> Context {
    let ctx = Context::default();
    install_fonts(&ctx);
    photophore::install(&ctx, Theme::default().direction(direction));
    ctx
}

/// One frame: `draw` gets a ui `width` wide at the origin. Returns the shapes painted.
fn frame(ctx: &Context, width: f32, draw: impl FnOnce(&mut Ui)) -> Vec<egui::epaint::ClippedShape> {
    let mut draw = Some(draw);
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        let mut child = ui.new_child(
            UiBuilder::new().max_rect(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 600.0))),
        );
        (draw.take().unwrap())(&mut child);
    });
    out.textures_delta.clear();
    out.shapes
}

fn rect_of(seen: &Seen, name: &str) -> Rect {
    seen.borrow()
        .iter()
        .rev()
        .find(|(n, _)| *n == name)
        .map(|(_, r)| *r)
        .unwrap_or_else(|| panic!("{name} was not shown: {:?}", seen.borrow()))
}

#[test]
fn a_row_puts_its_children_side_by_side_with_the_gap() {
    let ctx = context(Direction::Ltr);
    let seen = Seen::default();
    let mut height = 0.0;
    frame(&ctx, 300.0, |ui| {
        let row = Row::new()
            .gap(Space::S8)
            .padding(Space::S12)
            .add(block(&seen, "a", 40.0, 20.0))
            .add(block(&seen, "b", 40.0, 20.0))
            .add(block(&seen, "c", 40.0, 20.0));
        height = row.show(ui).rect.height();
    });
    let xs: Vec<f32> = ["a", "b", "c"]
        .iter()
        .map(|n| rect_of(&seen, n).left())
        .collect();
    assert_eq!(xs, [12.0, 60.0, 108.0]);
    assert_eq!(rect_of(&seen, "a").top(), 12.0);
    assert_eq!(height, 44.0);
}

#[test]
fn grow_takes_the_rest() {
    let ctx = context(Direction::Ltr);
    let seen = Seen::default();
    frame(&ctx, 300.0, |ui| {
        Row::new()
            .padding(Space::S12)
            .add(block(&seen, "a", 40.0, 20.0))
            .add(Spacer::grow())
            .add(block(&seen, "b", 40.0, 20.0))
            .show(ui);
    });
    assert_eq!(rect_of(&seen, "b").right(), 288.0);
}

#[test]
fn a_column_stacks_and_aligns() {
    let ctx = context(Direction::Ltr);
    let seen = Seen::default();
    frame(&ctx, 300.0, |ui| {
        Column::new()
            .gap(Space::S8)
            .align(Align::Center)
            .add(block(&seen, "small", 40.0, 20.0))
            .add(block(&seen, "wide", 100.0, 20.0))
            .show(ui);
    });
    assert_eq!(rect_of(&seen, "small").left(), 130.0);
    assert_eq!(rect_of(&seen, "wide").top(), 28.0);
    let seen = Seen::default();
    frame(&ctx, 300.0, |ui| {
        Column::new()
            .align(Align::Stretch)
            .add(block(&seen, "small", 40.0, 20.0))
            .show(ui);
    });
    assert_eq!(rect_of(&seen, "small").width(), 300.0);
}

#[test]
fn justify_space_between() {
    let ctx = context(Direction::Ltr);
    let seen = Seen::default();
    frame(&ctx, 300.0, |ui| {
        Row::new()
            .justify(Justify::SpaceBetween)
            .add(block(&seen, "a", 40.0, 20.0))
            .add(block(&seen, "b", 40.0, 20.0))
            .add(block(&seen, "c", 40.0, 20.0))
            .show(ui);
    });
    let xs: Vec<f32> = ["a", "b", "c"]
        .iter()
        .map(|n| rect_of(&seen, n).left())
        .collect();
    assert_eq!(xs, [0.0, 130.0, 260.0]);
}

#[test]
fn a_wrapping_row_breaks_by_its_own_width() {
    let ctx = context(Direction::Ltr);
    let names = ["1", "2", "3", "4", "5", "6"];
    for (width, per_row, height) in [(200.0, 3, 48.0), (130.0, 2, 76.0)] {
        let seen = Seen::default();
        let mut took = 0.0;
        frame(&ctx, width, |ui| {
            let mut row = Row::wrapping().gap(Space::S8);
            for n in names {
                row = row.add(block(&seen, n, 60.0, 20.0));
            }
            took = row.show(ui).rect.height();
        });
        assert_eq!(took, height, "at {width}");
        for (i, n) in names.iter().enumerate() {
            let r = rect_of(&seen, n);
            assert_eq!(r.left(), (i % per_row) as f32 * 68.0, "{n} at {width}");
            assert_eq!(r.top(), (i / per_row) as f32 * 28.0, "{n} at {width}");
        }
    }
}

#[test]
fn stack_below_turns_a_row_into_a_column() {
    let ctx = context(Direction::Ltr);
    for (width, side_by_side) in [(500.0, true), (300.0, false)] {
        let seen = Seen::default();
        frame(&ctx, width, |ui| {
            Row::new()
                .gap(Space::S16)
                .stack_below(400.0)
                .add(block(&seen, "a", 120.0, 20.0))
                .add(block(&seen, "b", 120.0, 20.0))
                .show(ui);
        });
        let (a, b) = (rect_of(&seen, "a"), rect_of(&seen, "b"));
        if side_by_side {
            assert_eq!((a.top(), b.left()), (0.0, 136.0), "at {width}");
        } else {
            assert_eq!((b.left(), b.top()), (0.0, 36.0), "at {width}");
        }
    }
}

#[test]
fn right_to_left_turns_a_row_over_once() {
    let ctx = context(Direction::Rtl);
    let seen = Seen::default();
    frame(&ctx, 300.0, |ui| {
        Row::new()
            .gap(Space::S8)
            .padding(Space::S12)
            .add(block(&seen, "first", 40.0, 20.0))
            .add(block(&seen, "second", 40.0, 20.0))
            .show(ui);
    });
    assert_eq!(rect_of(&seen, "first").right(), 288.0);
    assert_eq!(rect_of(&seen, "second").right(), 240.0);

    // A row inside a row: the inner row stands first (at the right), and inside it A is at its right.
    let seen = Seen::default();
    frame(&ctx, 300.0, |ui| {
        Row::new()
            .gap(Space::S8)
            .add(
                Row::new()
                    .gap(Space::S8)
                    .add(block(&seen, "A", 40.0, 20.0))
                    .add(block(&seen, "B", 40.0, 20.0)),
            )
            .add(block(&seen, "C", 40.0, 20.0))
            .show(ui);
    });
    let (a, b, c) = (
        rect_of(&seen, "A"),
        rect_of(&seen, "B"),
        rect_of(&seen, "C"),
    );
    assert_eq!(a.right(), 300.0);
    assert_eq!(b.right(), 252.0);
    assert_eq!(c.right(), 204.0);

    // In a column, Start is the right.
    let seen = Seen::default();
    frame(&ctx, 300.0, |ui| {
        Column::new()
            .align(Align::Start)
            .add(block(&seen, "small", 40.0, 20.0))
            .show(ui);
    });
    assert_eq!(rect_of(&seen, "small").right(), 300.0);
}

#[test]
fn too_much_content_shrinks_then_is_clipped() {
    let ctx = context(Direction::Ltr);
    let seen = Seen::default();
    let shapes = frame(&ctx, 300.0, |ui| {
        let mut row = Row::new().gap(Space::S8);
        for n in ["1", "2", "3", "4"] {
            let mut b = block(&seen, n, 120.0, 20.0);
            b.item = Item::new().shrink(0.0);
            row = row.add(b);
        }
        row.show(ui);
    });
    assert_eq!(rect_of(&seen, "1").width(), 120.0);
    // what can be seen of each shape (its bounds within its clip) stays inside the row
    for shape in &shapes {
        let seen = shape
            .shape
            .visual_bounding_rect()
            .intersect(shape.clip_rect);
        assert!(seen.right() <= 300.0 + 0.01, "drawn past the row: {seen:?}");
    }
    // with shrink, they share what there is
    let seen = Seen::default();
    frame(&ctx, 300.0, |ui| {
        let mut row = Row::new().gap(Space::S8);
        for n in ["1", "2", "3", "4"] {
            row = row.add(block(&seen, n, 120.0, 20.0));
        }
        row.show(ui);
    });
    assert!((rect_of(&seen, "4").right() - 300.0).abs() < 0.01);
}

/// A piece that measures whatever it is told to.
struct Odd(Vec2);
impl Piece for Odd {
    fn measure(&mut self, _ui: &Ui, _id: Id, _max: Vec2) -> Vec2 {
        self.0
    }
    fn show(&mut self, ui: &mut Ui, _id: Id, rect: Rect) {
        ui.painter().rect_filled(rect, 0.0, Color32::WHITE);
    }
}

#[test]
fn odd_room_does_not_fall_over() {
    let ctx = context(Direction::Rtl);
    for width in [0.0, -10.0, f32::NAN, f32::INFINITY] {
        for odd in [
            vec2(f32::NAN, 10.0),
            vec2(f32::INFINITY, f32::INFINITY),
            vec2(-5.0, -5.0),
        ] {
            let mut out = ctx.run_ui(RawInput::default(), |ui| {
                let id = Id::unique("odd row");
                let mut row = Row::new()
                    .gap(Space::S8)
                    .add(Odd(odd))
                    .add(Text::new("שלום"))
                    .add(Column::new().add(Odd(odd)));
                let size = row.measure(ui, id, vec2(width, f32::INFINITY));
                Piece::show(
                    &mut row,
                    ui,
                    id,
                    Rect::from_min_size(pos2(0.0, 0.0), vec2(width, size.y)),
                );
            });
            out.textures_delta.clear();
            let bad = common::bad_points(&out.shapes);
            assert!(bad.is_empty(), "width {width}, child {odd:?}: {bad:?}");
        }
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "timing is for release builds")]
fn eight_deep_is_quick() {
    fn nest(depth: usize) -> Row<'static> {
        let mut row = Row::new()
            .gap(Space::S4)
            .add(Text::new("one"))
            .add(Text::new("שתיים"))
            .add(Text::new("three"));
        if depth > 0 {
            row = row.add(Column::new().gap(Space::S4).add(nest(depth - 1)));
        }
        row
    }
    let ctx = context(Direction::Ltr);
    let started = std::time::Instant::now();
    for _ in 0..100 {
        frame(&ctx, 900.0, |ui| {
            nest(8).show(ui);
        });
    }
    let took = started.elapsed().as_secs_f32();
    assert!(took < 1.6, "100 frames took {took} s");
}

#[test]
fn a_stack_is_as_big_as_its_biggest_child_and_draws_in_order() {
    let ctx = context(Direction::Ltr);
    let seen = Seen::default();
    let mut took = Vec2::ZERO;
    frame(&ctx, 300.0, |ui| {
        let id = Id::unique("stack");
        let mut stack = Stack::new()
            .align(Align::Center, Align::Center)
            .add(block(&seen, "big", 100.0, 60.0))
            .add(block(&seen, "small", 40.0, 20.0));
        took = stack.measure(ui, id, vec2(300.0, f32::INFINITY));
        Piece::show(
            &mut stack,
            ui,
            id,
            Rect::from_min_size(pos2(0.0, 0.0), took),
        );
    });
    assert_eq!(took, vec2(100.0, 60.0));
    let order: Vec<&str> = seen.borrow().iter().map(|(n, _)| *n).collect();
    assert_eq!(order, ["big", "small"]);
    assert_eq!(
        rect_of(&seen, "small").center(),
        rect_of(&seen, "big").center()
    );
    // padding adds round it; Stretch fills
    let seen = Seen::default();
    frame(&ctx, 300.0, |ui| {
        let id = Id::unique("stack");
        let mut stack = Stack::new()
            .padding(Space::S8)
            .align(Align::Stretch, Align::Stretch)
            .add(block(&seen, "big", 100.0, 60.0))
            .add(block(&seen, "small", 40.0, 20.0));
        took = stack.measure(ui, id, vec2(300.0, f32::INFINITY));
        Piece::show(
            &mut stack,
            ui,
            id,
            Rect::from_min_size(pos2(0.0, 0.0), took),
        );
    });
    assert_eq!(took, vec2(116.0, 76.0));
    assert_eq!(
        rect_of(&seen, "small"),
        Rect::from_min_size(pos2(8.0, 8.0), vec2(100.0, 60.0))
    );
}

#[test]
fn a_stack_starts_on_the_right_from_the_right() {
    let ctx = context(Direction::Rtl);
    let seen = Seen::default();
    frame(&ctx, 300.0, |ui| {
        Stack::new()
            .add(block(&seen, "big", 100.0, 60.0))
            .add(block(&seen, "small", 40.0, 20.0))
            .show(ui);
    });
    // the stack takes the width it is shown in; Start is its right
    assert_eq!(rect_of(&seen, "small").right(), 300.0);
    assert_eq!(rect_of(&seen, "small").top(), 0.0);
}

#[test]
fn text_given_more_room_stands_on_its_own_side() {
    let ctx = context(Direction::Ltr);
    // where the painted text starts and ends, for a line shown in a 300 wide rect
    let painted = |line: &'static str| {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let id = Id::unique(line);
            let mut text = Text::new(line);
            let size = text.measure(ui, id, vec2(300.0, f32::INFINITY));
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(300.0, size.y));
            let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
            Piece::show(&mut text, &mut child, id, rect);
        });
        out.textures_delta.clear();
        let mut span = (f32::INFINITY, f32::NEG_INFINITY);
        for shape in &out.shapes {
            if let egui::Shape::Text(t) = &shape.shape {
                span.0 = span.0.min(t.pos.x);
                span.1 = span.1.max(t.pos.x + t.galley.size().x);
            }
        }
        span
    };
    let latin = painted("Hello");
    let hebrew = painted("שלום");
    assert!(latin.0 < 1.0, "{latin:?}");
    assert!((hebrew.1 - 300.0).abs() < 1.0, "{hebrew:?}");
}

#[test]
fn stack_below_works_inside_another_container() {
    let ctx = context(Direction::Ltr);
    for align in [Align::Start, Align::Stretch] {
        for (width, side_by_side) in [(1000.0, true), (500.0, false)] {
            let seen = Seen::default();
            frame(&ctx, width, |ui| {
                Column::new()
                    .align(align)
                    .add(
                        Row::new()
                            .gap(Space::S16)
                            .stack_below(560.0)
                            .add(block(&seen, "a", 100.0, 20.0))
                            .add(block(&seen, "b", 100.0, 20.0)),
                    )
                    .show(ui);
            });
            let (a, b) = (rect_of(&seen, "a"), rect_of(&seen, "b"));
            assert_eq!(
                (a.height(), b.height()),
                (20.0, 20.0),
                "{align:?} at {width}"
            );
            if side_by_side {
                assert_eq!((b.left(), b.top()), (116.0, 0.0), "{align:?} at {width}");
            } else {
                assert_eq!((b.left(), b.top()), (0.0, 36.0), "{align:?} at {width}");
            }
        }
    }
}

#[test]
fn a_squeezed_text_is_not_drawn_over_its_neighbour() {
    let ctx = context(Direction::Ltr);
    let seen = Seen::default();
    let shapes = frame(&ctx, 200.0, |ui| {
        Row::new()
            .add(Text::new("A rather long line of words that will not fit"))
            .add(block(&seen, "b", 100.0, 20.0))
            .show(ui);
    });
    let b = rect_of(&seen, "b");
    for shape in &shapes {
        if let egui::Shape::Text(_) = &shape.shape {
            assert!(
                shape.clip_rect.right() <= b.left() + 0.01,
                "text clipped at {:?}, its neighbour starts at {}",
                shape.clip_rect,
                b.left()
            );
        }
    }
}

#[test]
fn a_field_beside_its_label_leaves_the_label_whole() {
    let ctx = context(Direction::Ltr);
    let mut name = String::from("Friday night");
    let mut label = Vec2::ZERO;
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        label = Text::new("Name").measure(ui, Id::unique("l"), Vec2::INFINITY);
    });
    out.textures_delta.clear();
    let shapes = frame(&ctx, 400.0, |ui| {
        Row::new()
            .gap(Space::S8)
            .align(Align::Center)
            .add(Text::new("Name"))
            .add(photophore::text::TextField::singleline(&mut name))
            .show(ui);
    });
    // the label's text is clipped no narrower than the label
    for shape in &shapes {
        if let egui::Shape::Text(t) = &shape.shape
            && t.galley.text() == "Name"
        {
            assert!(
                shape.clip_rect.width() >= label.x - 0.01,
                "{:?} < {label:?}",
                shape.clip_rect
            );
        }
    }
}

#[test]
fn shadows_are_not_cut_at_the_container_edge() {
    let ctx = context(Direction::Ltr);
    let shapes = frame(&ctx, 300.0, |ui| {
        Row::new()
            .add(photophore::widgets::Button::new("Save"))
            .show(ui);
    });
    // the button's shadow reaches below the row: the clip leaves it room
    let row_bottom = shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(t) => Some(t.pos.y),
            _ => None,
        })
        .next()
        .expect("a label");
    let deepest_clip = shapes
        .iter()
        .map(|s| s.clip_rect.bottom())
        .fold(f32::MIN, f32::max);
    assert!(
        deepest_clip >= 44.0 + 16.0,
        "clip ends at {deepest_clip} (label at {row_bottom})"
    );
}
