//! The check: what it finds, and what it does not.

use egui::{Color32, Id, Rect, Ui, pos2, vec2};
use photophore::layout::{Column, Piece, Space};
use photophore::text::Text;
use photophore::widgets::{Button, IconButton, Toggle};
use photophore_check::{Kind, Options, check};

fn kinds(report: &photophore_check::Report) -> Vec<Kind> {
    let mut k: Vec<Kind> = report.findings.iter().map(|f| f.kind).collect();
    k.sort_by_key(|k| *k as u8);
    k.dedup();
    k
}

#[test]
fn a_clean_screen_is_clean() {
    let report = check(Options::default(), |ui: &mut Ui| {
        let mut on = true;
        Column::new()
            .gap(Space::S16)
            .padding(Space::S24)
            .add(Button::new("Save"))
            .add(Toggle::new(&mut on).label("Wi-Fi"))
            .show(ui);
    })
    .expect("checked");
    assert!(report.is_clean(), "{}", report.json());
}

#[test]
fn low_contrast_is_found() {
    let report = check(Options::default(), |ui: &mut Ui| {
        let look = photophore::look(ui);
        let faint = photophore::palette::mix(look.tokens.bg, look.tokens.text, 0.15);
        ui.add(Text::new("Hard to read").colour(faint));
        ui.add(Button::new("Save"));
    })
    .expect("checked");
    assert!(
        kinds(&report).contains(&Kind::Contrast),
        "{}",
        report.json()
    );
}

#[test]
fn a_tiny_control_is_found() {
    let report = check(Options::default(), |ui: &mut Ui| {
        let mut b = IconButton::new("plus", "Add");
        let id = Id::unique("tiny");
        b.show(
            ui,
            id,
            Rect::from_min_size(pos2(40.0, 40.0), vec2(16.0, 16.0)),
        );
        ui.add(Text::new("Words"));
    })
    .expect("checked");
    assert!(kinds(&report).contains(&Kind::HitArea), "{}", report.json());
}

#[test]
fn overlap_and_no_name_are_found() {
    let report = check(Options::default(), |ui: &mut Ui| {
        let id = Id::unique("a");
        Button::new("One").show(
            ui,
            id,
            Rect::from_min_size(pos2(40.0, 40.0), vec2(120.0, 44.0)),
        );
        Button::new("Two").show(
            ui,
            id.with(1),
            Rect::from_min_size(pos2(100.0, 50.0), vec2(120.0, 44.0)),
        );
        IconButton::new("plus", "").show(
            ui,
            id.with(2),
            Rect::from_min_size(pos2(300.0, 40.0), vec2(44.0, 44.0)),
        );
    })
    .expect("checked");
    let k = kinds(&report);
    assert!(
        k.contains(&Kind::Overlap) && k.contains(&Kind::NoName),
        "{}",
        report.json()
    );
}

#[test]
fn off_scale_spacing_is_found() {
    let report = check(Options::default(), |ui: &mut Ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add(Button::new("One"));
            ui.add_space(5.0);
            ui.add(Button::new("Two"));
        });
    })
    .expect("checked");
    assert!(kinds(&report).contains(&Kind::Spacing), "{}", report.json());
}

#[test]
fn plain_egui_is_unknown_not_clean() {
    let report = check(Options::default(), |ui: &mut Ui| {
        let _ = ui.button("Plain");
    })
    .expect("checked");
    assert!(!report.is_clean());
    assert!(kinds(&report).contains(&Kind::Unknown), "{}", report.json());
}

#[test]
fn odd_screens() {
    assert!(check(Options::default(), |_ui: &mut Ui| panic!("a broken screen")).is_err());
    let tiny = Options {
        size: vec2(0.0, 0.0),
        ..Options::default()
    };
    let report = check(tiny, |ui: &mut Ui| {
        ui.add(Button::new("Save"));
    })
    .expect("checked");
    assert!(report.findings.is_empty());
}

#[test]
fn the_report_is_the_same_twice() {
    let screen = |ui: &mut Ui| {
        ui.add(Text::new("Hard").colour(Color32::from_gray(40)));
        ui.add(Button::new("Save"));
    };
    let a = check(Options::default(), screen).expect("checked").json();
    let b = check(Options::default(), screen).expect("checked").json();
    assert_eq!(a, b);
}

#[test]
fn it_writes_a_picture_and_json() {
    let report = check(Options::default(), |ui: &mut Ui| {
        ui.add(Button::new("Save"));
    })
    .expect("checked");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("photophore-check-test");
    let _ = std::fs::remove_dir_all(&dir);
    report.write(&dir).expect("written");
    assert!(
        dir.join("ltr.png").exists()
            && dir.join("rtl.png").exists()
            && dir.join("report.json").exists()
    );
    let json = std::fs::read_to_string(dir.join("report.json")).unwrap();
    assert!(json.starts_with('{') && json.contains("\"findings\""));
}

#[test]
fn switched_off_words_are_not_judged_for_contrast() {
    let report = check(Options::default(), |ui: &mut Ui| {
        ui.add(Button::new("Save").enabled(false));
        ui.add(Text::new("Words"));
    })
    .expect("checked");
    assert!(
        !kinds(&report).contains(&Kind::Contrast),
        "{}",
        report.json()
    );
}

#[test]
fn controls_of_different_sizes_are_not_measured_for_spacing() {
    use photophore::widgets::ControlSize;
    let report = check(Options::default(), |ui: &mut Ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add(Button::new("Small").size(ControlSize::Small));
            ui.add_space(5.0);
            ui.add(Button::new("Large").size(ControlSize::Large));
        });
    })
    .expect("checked");
    assert!(
        !kinds(&report).contains(&Kind::Spacing),
        "{}",
        report.json()
    );
}

// The final review's findings.

#[test]
fn the_json_parses_for_any_screen() {
    let plain = check(Options::default(), |ui: &mut Ui| {
        let _ = ui.button("Plain");
    })
    .expect("checked");
    let empty = check(Options::default(), |_: &mut Ui| {}).expect("checked");
    let kit = check(Options::default(), |ui: &mut Ui| {
        ui.add(Button::new("Save \"it\" \u{1}"));
        ui.add(Text::new("שלום"));
    })
    .expect("checked");
    for report in [plain, empty, kit] {
        let json = report.json();
        serde_json::from_str::<serde_json::Value>(&json).unwrap_or_else(|e| panic!("{e}: {json}"));
    }
}

#[test]
fn controls_scrolled_away_do_not_overlap() {
    let report = check(Options::default(), |ui: &mut Ui| {
        egui::ScrollArea::vertical()
            .max_height(200.0)
            .show(ui, |ui| {
                for i in 0..20 {
                    ui.add(Button::new(&format!("Item {i}")));
                }
            });
        ui.add(Button::new("Footer"));
    })
    .expect("checked");
    assert!(
        !kinds(&report).contains(&Kind::Overlap),
        "{}",
        report.json()
    );
}

#[test]
fn a_screen_that_installs_its_theme_is_still_checked_from_the_right() {
    use std::sync::{Arc, Mutex};
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen2 = seen.clone();
    check(Options::default(), move |ui: &mut Ui| {
        photophore::install(ui.ctx(), photophore::theme::Theme::default());
        seen2.lock().unwrap().push(photophore::look(ui).rtl);
        ui.add(Button::new("Save"));
    })
    .expect("checked");
    assert!(
        seen.lock().unwrap().contains(&true),
        "the right-to-left run stayed right to left"
    );
}

#[test]
fn plain_text_beside_kit_text_is_unknown() {
    let report = check(Options::default(), |ui: &mut Ui| {
        ui.add(Text::new("Kit words"));
        ui.colored_label(Color32::from_gray(30), "Plain words");
        ui.add(Button::new("Save"));
    })
    .expect("checked");
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.kind == Kind::Unknown && f.message.contains("Plain words")),
        "{}",
        report.json()
    );
}

#[test]
fn notes_and_the_skeleton_pass_by_night_and_by_day() {
    use photophore::feedback::{Outcome, Skeleton};
    use photophore::text::TextField;
    use photophore::theme::{Mode, Theme};
    for mode in [Mode::Dark, Mode::Light] {
        let options = Options {
            theme: Theme::default().mode(mode),
            ..Options::default()
        };
        let report = check(options, |ui: &mut Ui| {
            let (mut good, mut bad) = (String::from("Friday"), String::from("Fr"));
            Column::new()
                .gap(Space::S16)
                .padding(Space::S24)
                .add(
                    TextField::singleline(&mut good)
                        .label("Day")
                        .note(Outcome::Good, "Saved"),
                )
                .add(
                    TextField::singleline(&mut bad)
                        .label("Name")
                        .note(Outcome::Bad, "Too short"),
                )
                .add(Skeleton::text(3))
                .show(ui);
        })
        .expect("checked");
        assert!(report.is_clean(), "{mode:?}: {}", report.json());
    }
}

#[test]
fn an_open_menu_and_dialog_pass() {
    use photophore::overlay::{Dialog, Menu, MenuItem, dropdown, menu_id, open};
    use photophore::theme::{Mode, Theme};
    for mode in [Mode::Dark, Mode::Light] {
        let options = Options {
            theme: Theme::default().mode(mode),
            ..Options::default()
        };
        let report = check(options, |ui: &mut Ui| {
            let r = ui.add(Button::secondary("Actions"));
            open(ui.ctx(), menu_id(&r));
            dropdown(
                &r,
                Menu::new()
                    .item(MenuItem::new("Rename").icon("edit").shortcut("R"))
                    .item(MenuItem::new("Duplicate").icon("copy"))
                    .separator()
                    .item(MenuItem::new("Lock").icon("lock").enabled(false))
                    .item(MenuItem::new("Delete").icon("trash").danger(true)),
            );
        })
        .expect("checked");
        assert!(report.is_clean(), "menu {mode:?}: {}", report.json());
        let report = check(options, |ui: &mut Ui| {
            let id = Id::unique("check-dialog");
            open(ui.ctx(), id);
            Dialog::new(id)
                .icon("trash")
                .title("Delete this show?")
                .text("This cannot be undone.")
                .danger(true)
                .confirm("Delete")
                .cancel("Cancel")
                .show(ui.ctx());
        })
        .expect("checked");
        assert!(report.is_clean(), "dialog {mode:?}: {}", report.json());
    }
}

#[test]
fn only_neighbours_are_measured_for_spacing() {
    // Three touching rows: neighbours are 0 apart (on the scale); the first and the third are
    // 30 apart with the second between them, which is not a gap.
    let report = check(Options::default(), |ui: &mut Ui| {
        for (i, name) in ["One", "Two", "Three"].into_iter().enumerate() {
            let rect = Rect::from_min_size(pos2(40.0, 40.0 + i as f32 * 30.0), vec2(160.0, 30.0));
            let mut b = Button::secondary(name).size(photophore::widgets::ControlSize::Small);
            b.show(ui, Id::unique(("row", i)), rect);
        }
    })
    .expect("checked");
    assert!(report.is_clean(), "{}", report.json());
}

#[test]
fn tabs_and_trees_are_checked_and_pass() {
    use photophore::navigation::{Tabs, Tree, TreeNode, TreeState};
    use photophore::theme::{Mode, Theme};
    for mode in [Mode::Dark, Mode::Light] {
        let options = Options {
            theme: Theme::default().mode(mode),
            ..Options::default()
        };
        let report = check(options, |ui: &mut Ui| {
            let mut v = 0u8;
            Tabs::new(&mut v)
                .tab(0, "Cues")
                .tab(1, "Lights")
                .show(ui, |ui, _| {
                    let mut state = TreeState::default();
                    state.open.insert("a".into());
                    state.chosen = Some("b".into());
                    let roots = vec![
                        TreeNode::new("a", "folder", "Shows")
                            .child(TreeNode::new("b", "music", "Opening"))
                            .child(TreeNode::new("c", "music", "Peak")),
                        TreeNode::new("d", "folder", "Warehouse set"),
                    ];
                    ui.add(Tree::new(&mut state, &roots));
                });
        })
        .expect("checked");
        assert!(report.is_clean(), "{mode:?}: {}", report.json());
        let tab = report.findings.is_empty();
        let _ = tab;
    }
    // The check sees them: an unnamed tab is found.
    let report = check(Options::default(), |ui: &mut Ui| {
        let mut v = 0u8;
        Tabs::new(&mut v)
            .tab(0, "")
            .tab(1, "Lights")
            .show(ui, |_, _| {});
    })
    .expect("checked");
    assert!(kinds(&report).contains(&Kind::NoName), "{}", report.json());
}

#[test]
fn a_sidebar_with_search_passes() {
    use photophore::navigation::Sidebar;
    use photophore::theme::{Mode, Theme};
    for (mode, section_first) in [(Mode::Dark, true), (Mode::Light, false)] {
        let options = Options {
            theme: Theme::default().mode(mode),
            ..Options::default()
        };
        let report = check(options, move |ui: &mut Ui| {
            let (mut chosen, mut query) = (1u8, String::new());
            let mut bar = Sidebar::new(&mut chosen).search(&mut query, "Search");
            if section_first {
                bar = bar.section("Library");
            }
            bar.row(1, "home", "Home")
                .row(2, "layers", "Shows")
                .section("Saved")
                .row(3, "grid", "Scenes")
                .show(ui);
        })
        .expect("checked");
        assert!(
            report.is_clean(),
            "{mode:?} section first {section_first}: {}",
            report.json()
        );
    }
}

#[test]
fn inputs_pass() {
    use photophore::overlay::{Command, CommandPalette, open};
    use photophore::text::{
        Calendar, Date, DatePicker, NumberField, SearchField, StepperLook, TimeField,
    };
    use photophore::theme::{Mode, Theme};
    for mode in [Mode::Dark, Mode::Light] {
        let options = Options {
            theme: Theme::default().mode(mode),
            ..Options::default()
        };
        let report = check(options, |ui: &mut Ui| {
            let (mut q, mut x, mut w, mut c) = (String::from("lights"), 248.0, 240.0, 3.0);
            let mut date = Date::new(2027, 6, 17).unwrap();
            let (mut hour, mut minute) = (22u8, 30u8);
            Column::new()
                .gap(Space::S16)
                .padding(Space::S24)
                .add(SearchField::new(&mut q).hint("Search").label("Search"))
                .add(NumberField::new(&mut x).label("X"))
                .add(
                    NumberField::new(&mut w)
                        .label("Width")
                        .unit("px")
                        .stepper(true),
                )
                .add(
                    NumberField::new(&mut c)
                        .label("Copies")
                        .stepper(true)
                        .stepper_look(StepperLook::Ends),
                )
                .add(
                    DatePicker::new(&mut date)
                        .calendar(Calendar::english())
                        .label("Show date"),
                )
                .add(TimeField::new(&mut hour, &mut minute).label("Doors open"))
                .show(ui);
        })
        .expect("checked");
        assert!(report.is_clean(), "fields {mode:?}: {}", report.json());
        let report = check(options, |ui: &mut Ui| {
            let id = Id::unique("check-palette");
            open(ui.ctx(), id);
            CommandPalette::new(id)
                .command(
                    Command::new("save", "Save show")
                        .icon("check")
                        .shortcut("S")
                        .group("Actions"),
                )
                .command(
                    Command::new("export", "Export show")
                        .icon("upload")
                        .group("Actions"),
                )
                .command(
                    Command::new("settings", "Settings")
                        .icon("settings")
                        .group("Go to"),
                )
                .show(ui.ctx());
        })
        .expect("checked");
        assert!(report.is_clean(), "palette {mode:?}: {}", report.json());
    }
    // A number field is measured: one with no name is found.
    let report = check(Options::default(), |ui: &mut Ui| {
        let mut x = 1.0;
        ui.add(NumberField::new(&mut x));
    })
    .expect("checked");
    assert!(kinds(&report).contains(&Kind::NoName), "{}", report.json());
}

#[test]
fn picked_pieces_pass() {
    use photophore::navigation::MenuBar;
    use photophore::overlay::{Combobox, Menu, MenuItem, Popover, Sheet, open, popover_id};
    use photophore::text::{ShortcutField, TagField};
    use photophore::theme::{Mode, Theme};
    use photophore::widgets::{FileDrop, RangeSlider};
    for mode in [Mode::Dark, Mode::Light] {
        let options = Options {
            theme: Theme::default().mode(mode),
            ..Options::default()
        };
        let report = check(options, |ui: &mut Ui| {
            let (mut font, mut low, mut high) = (0usize, 40.0f32, 120.0f32);
            let mut tags = vec!["Techno".to_string(), "House".to_string()];
            let mut keys = Some(egui::KeyboardShortcut::new(
                egui::Modifiers::COMMAND,
                egui::Key::P,
            ));
            let _ = MenuBar::new()
                .menu("File", Menu::new().item(MenuItem::new("New")))
                .menu("Edit", Menu::new().item(MenuItem::new("Undo")))
                .show(ui);
            ui.add_space(16.0);
            Column::new()
                .gap(Space::S16)
                .padding(Space::S24)
                .add(
                    Combobox::new(&mut font)
                        .option(0usize, "Manrope")
                        .option(1, "Inter")
                        .label("Font"),
                )
                .add(RangeSlider::new(&mut low, &mut high, 0.0..=200.0).label("Price"))
                .add(TagField::new(&mut tags).label("Genres"))
                .add(ShortcutField::new(&mut keys).label("Play and pause"))
                .show(ui);
            let _ = FileDrop::new("Drop files here", "Drop to add")
                .choose("or choose files")
                .height(150.0)
                .show(ui);
        })
        .expect("checked");
        assert!(report.is_clean(), "closed {mode:?}: {}", report.json());
        let report = check(options, |ui: &mut Ui| {
            let r = ui.add(Button::secondary("Share"));
            open(ui.ctx(), popover_id(&r));
            Popover::new().label("Share link").show(&r, |ui| {
                ui.add(Button::secondary("Copy link"));
            });
        })
        .expect("checked");
        assert!(report.is_clean(), "popover {mode:?}: {}", report.json());
        let report = check(options, |ui: &mut Ui| {
            let id = Id::unique("check-sheet");
            open(ui.ctx(), id);
            let mut on = true;
            Sheet::new(id)
                .title("Filters")
                .confirm("Apply")
                .show(ui.ctx(), |ui| {
                    ui.add(Toggle::new(&mut on).label("Hide drafts"));
                });
        })
        .expect("checked");
        assert!(report.is_clean(), "sheet {mode:?}: {}", report.json());
    }
}

#[test]
fn text_at_a_clip_edge_is_measured_inside_it() {
    use photophore::text::TextStyle;
    use photophore::theme::{Mode, Theme};
    let options = Options {
        theme: Theme::default().mode(Mode::Light),
        ..Options::default()
    };
    let report = check(options, |ui: &mut Ui| {
        // A dark frame below the page, and a heading whose bottom is the page's clip edge.
        let frame = Rect::from_min_max(pos2(0.0, 200.0), pos2(4000.0, 4000.0));
        ui.painter().rect_filled(frame, 0.0, Color32::from_gray(30));
        let page = Rect::from_min_max(pos2(20.0, 100.0), pos2(400.0, 200.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(page));
        child.set_clip_rect(Rect::from_min_max(pos2(0.0, 0.0), pos2(4000.0, 200.0)));
        let h = Text::new("Dialogs").style(TextStyle::Heading);
        let size = {
            let mut probe = Text::new("Dialogs").style(TextStyle::Heading);
            Piece::measure(&mut probe, &child, egui::Id::NULL, vec2(400.0, 400.0))
        };
        child.add_space(100.0 - size.y);
        child.add(h);
    })
    .expect("checked");
    assert!(
        !kinds(&report).contains(&Kind::Contrast),
        "{}",
        report.json()
    );
}

#[test]
fn title_bars_pass() {
    use egui::os::OperatingSystem;
    use photophore::layout::Spacer;
    use photophore::navigation::{Sidebar, ToolButton, Toolbar};
    use photophore::theme::{Mode, Theme};
    for os in [OperatingSystem::Mac, OperatingSystem::Windows] {
        for mode in [Mode::Dark, Mode::Light] {
            let options = Options {
                theme: Theme::default().mode(mode),
                ..Options::default()
            };
            let report = check(options, move |ui: &mut Ui| {
                ui.ctx().set_os(os);
                let rtl = photophore::look(ui).rtl;
                let full = ui.ctx().content_rect();
                let (side, work) = if rtl {
                    (
                        Rect::from_x_y_ranges(full.right() - 236.0..=full.right(), full.y_range()),
                        Rect::from_x_y_ranges(full.left()..=full.right() - 236.0, full.y_range()),
                    )
                } else {
                    (
                        Rect::from_x_y_ranges(full.left()..=full.left() + 236.0, full.y_range()),
                        Rect::from_x_y_ranges(full.left() + 236.0..=full.right(), full.y_range()),
                    )
                };
                let mut place = 0u8;
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(side));
                Sidebar::new(&mut place)
                    .app("waves", "Noctiluca")
                    .row(0, "layers", "Shows")
                    .row(1, "grid", "Scenes")
                    .title_bar(true)
                    .show(&mut child);
                Toolbar::new()
                    .height(52.0)
                    .title_bar(true)
                    .add(Text::new("Friday night"))
                    .add(Spacer::grow())
                    .add(ToolButton::new("share", "Share"))
                    .show(ui, Rect::from_min_size(work.min, vec2(work.width(), 52.0)));
            })
            .expect("checked");
            assert!(report.is_clean(), "{os:?} {mode:?}: {}", report.json());
        }
    }
}

/// A panel named as a modal dialog, and a button in it and one outside it; `focus` picks
/// which (if any) has the focus.
fn dialog_screen(focus: Option<&'static str>) -> impl FnMut(&mut Ui) + Clone + 'static {
    move |ui: &mut Ui| {
        let panel = Rect::from_min_size(pos2(200.0, 100.0), vec2(300.0, 200.0));
        ui.interact(panel, Id::unique("probe-dialog"), egui::Sense::hover())
            .widget_info(|| {
                egui::WidgetInfo::labeled(egui::accesskit::Role::Dialog, true, "Rename")
            });
        let inside = ui.put(
            Rect::from_min_size(pos2(220.0, 240.0), vec2(120.0, 38.0)),
            Button::secondary("Cancel"),
        );
        let outside = ui.put(
            Rect::from_min_size(pos2(20.0, 20.0), vec2(120.0, 38.0)),
            Button::secondary("Behind"),
        );
        match focus {
            Some("Cancel") => inside.request_focus(),
            Some(_) => outside.request_focus(),
            None => {}
        }
    }
}

#[test]
fn an_open_dialog_without_the_focus_is_found() {
    let report = check(Options::default(), dialog_screen(Some("Behind"))).expect("checked");
    assert!(
        kinds(&report).contains(&Kind::DialogFocus),
        "{}",
        report.json()
    );
    let report = check(Options::default(), dialog_screen(Some("Cancel"))).expect("checked");
    assert!(
        !kinds(&report).contains(&Kind::DialogFocus),
        "{}",
        report.json()
    );
}

#[test]
fn a_dialog_with_no_focus_is_found() {
    let report = check(Options::default(), dialog_screen(None)).expect("checked");
    assert!(
        kinds(&report).contains(&Kind::DialogFocus),
        "{}",
        report.json()
    );
}

#[test]
fn the_focus_in_the_top_dialog_passes() {
    use photophore::overlay::{Dialog, Sheet, open};
    let report = check(Options::default(), |ui: &mut Ui| {
        let (sheet, dialog) = (
            Id::unique("check-sheet-under"),
            Id::unique("check-dialog-over"),
        );
        open(ui.ctx(), sheet);
        open(ui.ctx(), dialog);
        Sheet::new(sheet).title("Filters").show(ui.ctx(), |_| {});
        Dialog::new(dialog)
            .title("Discard the filters?")
            .confirm("Discard")
            .cancel("Keep")
            .show(ui.ctx());
    })
    .expect("checked");
    assert!(
        !kinds(&report).contains(&Kind::DialogFocus),
        "{}",
        report.json()
    );
}

#[test]
fn a_popover_is_not_judged() {
    use photophore::overlay::{Popover, open, popover_id};
    let report = check(Options::default(), |ui: &mut Ui| {
        let r = ui.add(Button::secondary("Share"));
        open(ui.ctx(), popover_id(&r));
        Popover::new().label("Share link").show(&r, |ui| {
            ui.add(Button::secondary("Copy link"));
        });
    })
    .expect("checked");
    assert!(
        !kinds(&report).contains(&Kind::DialogFocus),
        "{}",
        report.json()
    );
}

#[test]
fn a_tables_rows_are_checked_and_pass() {
    // A table's controls repeat a row apart by design: their gaps up and down are the row's,
    // not spacing to judge. Day and night, both directions.
    use photophore::data::{Column, Table, TableLook};
    use photophore::theme::{Mode, Theme};
    for mode in [Mode::Dark, Mode::Light] {
        for look in [TableLook::Lines, TableLook::Hollow] {
            let options = Options {
                theme: Theme::default().mode(mode),
                ..Options::default()
            };
            let report = check(options, move |ui: &mut Ui| {
                let mut chosen = vec![1];
                Table::new("shows", 4)
                    .look(look)
                    .column(Column::text("Show").grow())
                    .column(Column::number("BPM").width(70.0))
                    .column(Column::action())
                    .chosen(&mut chosen)
                    .show(ui, |cell| match cell.column {
                        0 => cell.text(["Friday night", "Sunrise", "Open air", "Encore"][cell.row]),
                        1 => cell.number(["128", "122", "130", "96"][cell.row]),
                        _ => cell.icon("more", "More"),
                    });
            })
            .expect("checked");
            assert!(report.is_clean(), "{mode:?} {look:?}: {}", report.json());
        }
    }
}

#[test]
fn two_tables_stacked_are_still_measured() {
    // Only one table's own rows repeat a row apart; two tables one under the other are
    // separate pieces, and the room between them is spacing like any other.
    use photophore::data::{Column, Table};
    let report = check(Options::default(), |ui: &mut Ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        for name in ["first", "second"] {
            let mut chosen = Vec::new();
            Table::new(name, 1)
                .column(Column::text("Show").grow())
                .chosen(&mut chosen)
                .show(ui, |cell| cell.text("Friday night"));
        }
    })
    .expect("checked");
    assert!(
        report.json().contains("not on the scale"),
        "the boxes of two tables are measured: {}",
        report.json()
    );
}
