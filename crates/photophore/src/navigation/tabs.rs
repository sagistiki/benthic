//! Tabs (row 27): the Segmented control, Raised by default and Block as the option, as tabs
//! over the content of the chosen one. The content slides the way the tab moved (row 60).

use egui::{Response, Ui, WidgetInfo};

use crate::motion::{Pages, PagesLook};
use crate::widgets::{Segmented, SegmentedLook};

/// `Tabs::new(&mut view).tab(View::Cues, "Cues").tab(View::Lights, "Lights").show(ui, |ui, view| ..)`.
/// Left and Right move between them (the other way in Hebrew). Its response is `changed()`
/// when another tab is chosen.
pub struct Tabs<'a, T: PartialEq + Clone> {
    current: &'a mut T,
    tabs: Vec<(T, &'a str)>,
    look: SegmentedLook,
}

impl<'a, T: PartialEq + Clone> Tabs<'a, T> {
    pub fn new(current: &'a mut T) -> Self {
        Self {
            current,
            tabs: Vec::new(),
            look: SegmentedLook::Raised,
        }
    }
    pub fn tab(mut self, value: T, label: &'a str) -> Self {
        self.tabs.push((value, label));
        self
    }
    /// Raised (the quiet default) or Block (the one main choice of a screen).
    pub fn look(self, look: SegmentedLook) -> Self {
        Self { look, ..self }
    }

    /// The tabs, and 16 under them the content of the chosen one, in a tab panel named by it.
    /// When the tab changes, the old content slides out and the new one in from the side of
    /// the new tab, so `content` is called for both while they move.
    pub fn show(self, ui: &mut Ui, mut content: impl FnMut(&mut Ui, &T)) -> Response {
        let Tabs {
            current,
            tabs,
            look,
        } = self;
        let mut control = Segmented::new(&mut *current).look(look).into_tabs();
        for (value, label) in &tabs {
            control = control.item(value.clone(), label);
        }
        let response = ui.add(control);
        ui.add_space(16.0);
        let index = tabs.iter().position(|(v, _)| v == &*current);
        let name = index.map(|i| tabs[i].1.to_string()).unwrap_or_default();
        let shown = &*current;
        let panel = Pages::new(&index)
            .look(PagesLook::Slide)
            .order(|i: &Option<usize>| i.map_or(-1, |i| i as i64))
            .id_salt(response.id)
            .show(ui, |ui, i| match i {
                Some(i) => content(ui, &tabs[*i].0),
                // No chosen tab: its content if it is the one shown, nothing as it leaves.
                None if index.is_none() => content(ui, shown),
                None => {}
            });
        panel.widget_info(|| WidgetInfo::labeled(egui::Role::TabPanel, true, name.clone()));
        response
    }
}
