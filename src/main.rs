//! Текстовый редактор — оболочка (GUI) для языкового процессора.

mod analyzer;
mod gui;
mod highlight;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(gui::APP_TITLE)
            .with_inner_size([980.0, 720.0])
            .with_min_inner_size([640.0, 420.0]),
        ..Default::default()
    };

    eframe::run_native(
        gui::APP_TITLE,
        options,
        Box::new(|creation_context| {
            gui::install_resources(&creation_context.egui_ctx);
            Ok(Box::new(gui::App::new()))
        }),
    )
}
