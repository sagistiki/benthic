//! The 2b review's findings, each pinned by a test.

use egui::accesskit::Role;
use egui::{Key, Rect, Ui, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use photophore::navigation::{
    Breadcrumbs, Sidebar, Tabs, ToolButton, Toolbar, Tree, TreeNode, TreeState,
};
use photophore::text::Text;
use photophore::theme::Theme;
use photophore::widgets::Button;

#[test]
fn a_tool_clicked_inside_a_toolbar_is_told() {
    let mut h = Harness::builder()
        .with_size(vec2(400.0, 100.0))
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, clicked: &mut bool| {
                photophore::install(ui.ctx(), Theme::default());
                Toolbar::new()
                    .add(ToolButton::new("cursor", "Select").clicked(clicked))
                    .show(ui, Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 52.0)));
            },
            false,
        );
    h.run();
    h.get_by_label("Select").click();
    h.run_steps(1);
    assert!(*h.state(), "the click is told");
}

#[test]
fn a_long_sidebar_scrolls_above_its_footer() {
    let mut h = Harness::builder()
        .with_size(vec2(400.0, 420.0))
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, v: &mut usize| {
                photophore::install(ui.ctx(), Theme::default());
                let mut s = Sidebar::new(v).section("Library");
                for i in 0..15 {
                    s = s.row(
                        i,
                        "layers",
                        [
                            "Row 0", "Row 1", "Row 2", "Row 3", "Row 4", "Row 5", "Row 6", "Row 7",
                            "Row 8", "Row 9", "Row 10", "Row 11", "Row 12", "Row 13", "Row 14",
                        ][i],
                    );
                }
                s.footer(Text::new("Foot")).show(ui);
            },
            0usize,
        );
    h.run();
    let foot = h.get_by_label("Foot").rect();
    for node in h.query_all_by_role(Role::Button) {
        let r = node.rect();
        assert!(
            r.top() < foot.top(),
            "no row starts under the footer: {r:?} {foot:?}"
        );
    }
    h.get_by_label("Row 0").focus();
    h.run();
    for _ in 0..14 {
        h.key_press(Key::ArrowDown);
        h.run();
    }
    let last = h.get_by_label("Row 14").rect();
    assert!(
        last.bottom() <= foot.top() + 0.5 && last.top() >= 0.0,
        "scrolled into view: {last:?}"
    );
}

#[test]
fn a_long_last_step_is_cut_to_its_room() {
    let mut h = Harness::builder()
        .with_size(vec2(220.0, 80.0))
        .build_ui(|ui| {
            photophore::install(ui.ctx(), Theme::default());
            Breadcrumbs::new(&["Shows", "A show with a name far too long for its place"]).show(ui);
        });
    h.run();
    photophore::record::start(&h.ctx);
    h.run_steps(1);
    let texts = photophore::record::take(&h.ctx);
    let last = texts
        .iter()
        .find(|t| t.text.starts_with("A show"))
        .expect("the last step");
    assert!(last.cut > 0.0, "cut");
    let room = h.ctx.content_rect().right() - 8.0;
    let shown = last.rect.left() + last.rect.width() - last.cut;
    assert!(shown <= room + 0.5, "inside its room: {shown} {room}");
}

fn tree_page() -> Harness<'static, TreeState> {
    Harness::builder()
        .with_size(vec2(400.0, 400.0))
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, s: &mut TreeState| {
                photophore::install(ui.ctx(), Theme::default());
                ui.add(Button::secondary("Above"));
                let roots = vec![
                    TreeNode::new("a", "folder", "Folder")
                        .child(TreeNode::new("b", "music", "Inside")),
                    TreeNode::new("c", "music", "Leaf"),
                ];
                ui.add(Tree::new(s, &roots));
                ui.add(Button::secondary("Below"));
            },
            TreeState::default(),
        )
}

#[test]
fn arrows_at_the_tree_ends_keep_focus_in_the_tree() {
    let mut h = tree_page();
    h.run();
    h.get_by_label("Folder").focus();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    assert!(
        h.get_by_label("Folder").is_focused(),
        "Up on the first row stays"
    );
    h.get_by_label("Leaf").focus();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    assert!(
        h.get_by_label("Leaf").is_focused(),
        "Down on the last row stays"
    );
    h.key_press(Key::ArrowRight);
    h.run();
    assert!(h.get_by_label("Leaf").is_focused(), "Right on a leaf stays");
}

#[test]
fn screen_readers_hear_open_level_and_chosen() {
    let mut h = tree_page();
    h.state_mut().open.insert("a".into());
    h.state_mut().chosen = Some("b".into());
    h.run();
    let folder = h.get_by_label("Folder");
    assert_eq!(folder.accesskit_node().data().is_expanded(), Some(true));
    assert_eq!(folder.accesskit_node().level(), Some(1));
    let inside = h.get_by_label("Inside");
    assert_eq!(inside.accesskit_node().level(), Some(2));
    assert_eq!(inside.accesskit_node().is_selected(), Some(true));
    assert_eq!(
        h.get_by_label("Leaf").accesskit_node().data().is_expanded(),
        None,
        "a leaf neither"
    );

    let mut t = Harness::builder()
        .with_size(vec2(400.0, 200.0))
        .build_ui_state(
            |ui: &mut Ui, v: &mut u8| {
                photophore::install(ui.ctx(), Theme::default());
                Tabs::new(v).tab(0, "One").tab(1, "Two").show(ui, |_, _| {});
            },
            0u8,
        );
    t.run();
    let one = t.get_by_role_and_label(Role::Tab, "One");
    assert_eq!(
        one.accesskit_node().is_selected(),
        Some(true),
        "a tab is selected, not pressed"
    );
    assert_eq!(
        t.get_by_role_and_label(Role::Tab, "Two")
            .accesskit_node()
            .is_selected(),
        Some(false)
    );
}

#[test]
fn a_folded_sidebar_without_a_mark_can_be_opened() {
    let mut h = Harness::builder()
        .with_size(vec2(300.0, 400.0))
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, s: &mut (u8, bool)| {
                photophore::install(ui.ctx(), Theme::default());
                Sidebar::new(&mut s.0)
                    .folded(&mut s.1)
                    .row(0, "home", "Home")
                    .show(ui);
            },
            (0u8, true),
        );
    h.run();
    h.get_by_label("Open the sidebar").click();
    h.run();
    assert!(!h.state().1, "opened");
    h.get_by_label("Fold the sidebar").click();
    h.run();
    assert!(h.state().1, "folded again");
}
