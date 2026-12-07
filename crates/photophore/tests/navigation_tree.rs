//! The tree, as drawn on the people board: folders that open, the chosen row raised.

use egui::{Event, Key, Modifiers, PointerButton, Ui, pos2, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::navigation::{Tree, TreeNode, TreeState};
use photophore::theme::{Direction, Mode, Theme};

fn shows() -> Vec<TreeNode> {
    vec![
        TreeNode::new("shows", "folder", "Shows")
            .open_icon("folder-open")
            .child(
                TreeNode::new("friday", "folder", "Friday night")
                    .open_icon("folder-open")
                    .child(TreeNode::new("opening", "music", "Opening"))
                    .child(TreeNode::new("peak", "music", "Peak")),
            ),
        TreeNode::new("warehouse", "folder", "Warehouse set")
            .open_icon("folder-open")
            .child(TreeNode::new("intro", "music", "Intro")),
    ]
}

struct S {
    tree: TreeState,
    roots: Vec<TreeNode>,
    changes: usize,
}

fn page(theme: Theme, tree: TreeState) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(400.0, 400.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                if ui.add(Tree::new(&mut s.tree, &s.roots)).changed() {
                    s.changes += 1;
                }
            },
            S {
                tree,
                roots: shows(),
                changes: 0,
            },
        )
}

fn click_at(h: &Harness<'_, S>, at: egui::Pos2) {
    h.event(Event::PointerMoved(at));
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
}

#[test]
fn a_chevron_opens_and_a_row_chooses() {
    let mut h = page(Theme::default(), TreeState::default());
    h.run();
    assert!(h.query_by_label("Friday night").is_none(), "closed");
    let row = h.get_by_label("Shows").rect();
    click_at(&h, pos2(row.left() + 15.0, row.center().y));
    h.run();
    assert!(
        h.query_by_label("Friday night").is_some(),
        "the chevron opens it"
    );
    assert_eq!(h.state().tree.chosen, None, "the chevron does not choose");
    h.get_by_label("Friday night").click();
    h.run();
    assert_eq!(h.state().tree.chosen.as_deref(), Some("friday"));
    assert_eq!(h.state().changes, 1);
}

#[test]
fn the_keyboard_walks_the_tree() {
    let mut h = page(Theme::default(), TreeState::default());
    h.run();
    h.get_by_label("Shows").focus();
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    assert!(h.query_by_label("Friday night").is_some(), "Right opens");
    h.key_press(Key::ArrowRight);
    h.run();
    assert!(
        h.get_by_label("Friday night").is_focused(),
        "Right again goes in"
    );
    h.key_press(Key::ArrowLeft);
    h.run();
    assert!(
        h.get_by_label("Shows").is_focused(),
        "Left goes to the parent"
    );
    h.key_press(Key::ArrowLeft);
    h.run();
    assert!(
        h.query_by_label("Friday night").is_none(),
        "Left again closes"
    );
    h.key_press(Key::ArrowDown);
    h.run();
    assert!(
        h.get_by_label("Warehouse set").is_focused(),
        "Down to the next row"
    );
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().tree.chosen.as_deref(), Some("warehouse"));
}

#[test]
fn in_hebrew_it_indents_from_the_right() {
    let mut open = TreeState::default();
    open.open.insert("shows".into());
    let mut h = page(Theme::default().direction(Direction::Rtl), open);
    h.run();
    photophore::record::start(&h.ctx);
    h.run_steps(1);
    let texts = photophore::record::take(&h.ctx);
    let parent = texts.iter().find(|t| t.text == "Shows").expect("parent");
    let child = texts
        .iter()
        .find(|t| t.text == "Friday night")
        .expect("child");
    assert!(
        (parent.rect.right() - child.rect.right() - 18.0).abs() < 0.5,
        "{:?} {:?}",
        parent.rect,
        child.rect
    );
}

#[test]
fn a_tree_whose_nodes_go_away_does_not_panic() {
    let mut state = TreeState::default();
    state.open.insert("shows".into());
    state.open.insert("friday".into());
    state.chosen = Some("peak".into());
    let mut h = page(Theme::default(), state);
    h.run();
    assert!(h.query_by_label("Peak").is_some());
    h.state_mut().roots = vec![TreeNode::new("other", "folder", "Other")];
    h.run();
    assert!(h.query_by_label("Other").is_some());
    assert_eq!(h.state().tree.chosen, None, "the choice is dropped");
}

#[test]
fn tree_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "tree_night"),
        (Mode::Light, Direction::Rtl, "tree_day_rtl"),
    ] {
        let mut state = TreeState::default();
        state.open.insert("shows".into());
        state.open.insert("friday".into());
        state.chosen = Some("opening".into());
        let mut h = Harness::builder()
            .with_size(vec2(300.0, 200.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, s: &mut TreeState| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    let rtl = look.rtl;
                    let say = |en: &'static str, he: &'static str| if rtl { he } else { en };
                    let roots = vec![
                        TreeNode::new("shows", "folder", say("Shows", "מופעים"))
                            .open_icon("folder-open")
                            .child(
                                TreeNode::new("friday", "folder", say("Friday night", "ערב שישי"))
                                    .open_icon("folder-open")
                                    .child(TreeNode::new(
                                        "opening",
                                        "music",
                                        say("Opening", "פתיחה"),
                                    ))
                                    .child(TreeNode::new("peak", "music", say("Peak", "שיא"))),
                            ),
                        TreeNode::new("warehouse", "folder", say("Warehouse set", "סט המחסן"))
                            .child(TreeNode::new("x", "music", "x")),
                    ];
                    // (On a raised card, as on the board.)
                    let card = ui.max_rect().shrink(4.0);
                    photophore::surface::surface(
                        ui,
                        &look,
                        card,
                        18.0,
                        photophore::surface::Role::Surface,
                        0.3,
                    );
                    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(card.shrink(6.0)));
                    inner.add(Tree::new(s, &roots));
                },
                state,
            );
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}
