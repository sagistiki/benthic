//! Screen C alone in a Unified window: the page's bar is the title bar.
//! `cargo run -p benthic-gallery --example window` (`BENTHIC_RTL=1` for Hebrew).

use benthic::theme::{Direction, Theme};
use eframe::egui;

struct App {
    theme: Theme,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        benthic::install(ui.ctx(), self.theme);
        benthic::window::resize_edges(ui.ctx());
        // The Mac's buttons on the middle of the 52-point page bar.
        benthic::window::place_lights(ui.ctx(), frame, 52.0);
        benthic_gallery::window_screen(ui);
    }
}

fn main() -> eframe::Result {
    let rtl = std::env::var("BENTHIC_RTL").is_ok_and(|v| v == "1");
    let theme = Theme::default().direction(if rtl { Direction::Rtl } else { Direction::Ltr });
    let options = eframe::NativeOptions {
        viewport: benthic::window::unified(
            egui::ViewportBuilder::default()
                .with_inner_size([1200.0, 760.0])
                .with_title("Noctiluca"),
        ),
        ..Default::default()
    };
    eframe::run_native(
        "Noctiluca",
        options,
        Box::new(move |_| Ok(Box::new(App { theme }))),
    )
}
