//! The gallery's window. `cargo run -p photophore-gallery --release`

use eframe::egui;
use photophore_gallery::Gallery;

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
        "Photophore",
        options,
        Box::new(|_cc| Ok(Box::new(App(Gallery::default())))),
    )
}
