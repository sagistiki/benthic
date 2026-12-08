//! The gallery's window. `cargo run -p benthic-gallery --release`

use benthic_gallery::Gallery;
use eframe::egui;

struct App(Gallery);

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.0.ui(ui);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([900.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Benthic",
        options,
        Box::new(|_cc| Ok(Box::new(App(Gallery::default())))),
    )
}
