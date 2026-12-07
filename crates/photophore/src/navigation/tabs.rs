//! Tabs (row 27): the Segmented control, Raised by default and Block as the option, as tabs
//! over the content of the chosen one.

use egui::{Response, Ui, WidgetInfo};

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
    pub fn show(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &T)) -> Response {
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
        let name = tabs
            .iter()
            .find(|(v, _)| v == &*current)
            .map(|(_, l)| l.to_string())
            .unwrap_or_default();
        let panel = ui.scope(|ui| content(ui, &*current)).response;
        panel.widget_info(|| WidgetInfo::labeled(egui::Role::TabPanel, true, name.clone()));
        response
    }
}
