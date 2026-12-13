//! GUI текстового редактора языкового процессора.

mod actions;
mod diagnostics;
mod document;
mod editor;
mod files;
mod widgets;
mod windows;

#[cfg(test)]
mod tests;

use std::cell::Cell;

use crate::analyzer::{Message, ParserKind};
use eframe::egui::{self, ViewportCommand};
use egui_file_dialog::FileDialog;

use self::{
    diagnostics::DiagnosticHighlights,
    document::Document,
    files::{Pending, Purpose},
};

pub(crate) const APP_TITLE: &str = "Rust Syntax Analyzer";

pub(crate) const OUTPUT_FONT_MIN: f32 = 8.0;
pub(crate) const OUTPUT_FONT_MAX: f32 = 40.0;
pub(crate) const OUTPUT_FONT_DEFAULT: f32 = 15.0;
pub(crate) const EDITOR_FONT_MIN: f32 = 8.0;
pub(crate) const EDITOR_FONT_MAX: f32 = 60.0;
pub(crate) const EDITOR_FONT_DEFAULT: f32 = 30.0;
const EDITOR_FONT: &[u8] = include_bytes!("../../assets/font/IosevkaNerdFontMono-Regular.ttf");

pub(crate) struct App {
    document: Document,

    messages: Vec<Message>,
    parser: ParserKind,
    diagnostics: DiagnosticHighlights,
    editor_font: f32,
    output_font: f32,
    cursor_pos: (usize, usize),
    /// Последнее известное выделение (в символах). egui теряет его, когда редактор
    /// теряет фокус (например, при открытии меню), поэтому храним сами.
    sel: Cell<(usize, usize)>,
    status: String,
    last_title: String,

    clipboard: Option<arboard::Clipboard>,
    dialog: FileDialog,
    purpose: Option<Purpose>,
    after_save: Option<Pending>,
    pending: Option<Pending>,
    allow_close: bool,

    show_help: bool,
    show_about: bool,
    info_window: Option<windows::InfoTopic>,
    md_cache: egui_commonmark::CommonMarkCache,
}

impl App {
    pub(crate) fn new() -> Self {
        Self {
            document: Document::default(),
            messages: vec![],
            parser: ParserKind::default(),
            diagnostics: DiagnosticHighlights::default(),
            editor_font: EDITOR_FONT_DEFAULT,
            output_font: OUTPUT_FONT_DEFAULT,
            cursor_pos: (1, 1),
            sel: Cell::new((0, 0)),
            status: "Готово".into(),
            last_title: String::new(),
            clipboard: arboard::Clipboard::new().ok(),
            dialog: FileDialog::new(),
            purpose: None,
            after_save: None,
            pending: None,
            allow_close: false,
            show_help: false,
            show_about: false,
            info_window: None,
            md_cache: egui_commonmark::CommonMarkCache::default(),
        }
    }

    fn request_close(&mut self, ctx: &egui::Context) {
        if ctx.input(|input| input.viewport().close_requested())
            && !self.allow_close
            && self.document.is_modified()
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.pending = Some(Pending::Exit);
        }
    }

    fn update_title(&mut self, ctx: &egui::Context) {
        let title = format!(
            "{APP_TITLE} — {}{}",
            self.document.name(),
            if self.document.is_modified() {
                " *"
            } else {
                ""
            }
        );
        if title != self.last_title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }
    }

    fn show(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.request_close(&ctx);

        let mut actions = self.collect_shortcuts(&ctx);
        self.process_dropped_file(&ctx);
        self.process_file_dialog(&ctx);

        egui::Panel::top("menu").show(ui, |ui| {
            self.menu_bar(ui, &mut actions);
        });
        egui::Panel::top("toolbar").show(ui, |ui| {
            self.toolbar(ui, &mut actions);
        });
        egui::Panel::top("parser").show(ui, |ui| {
            self.parser_panel(ui);
        });
        self.status_bar(ui);

        let jump = self.output_panel(ui);
        egui::CentralPanel::default().show(ui, |ui| self.editor(ui));
        if let Some(index) = jump {
            self.focus_diagnostic(&ctx, index);
        }

        self.help_window(&ctx);
        self.about_window(&ctx);
        self.info_window(&ctx);
        self.save_prompt(&ctx);

        for action in actions {
            self.perform(&ctx, action);
        }

        self.document.record_change();
        self.update_title(&ctx);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

pub(crate) fn install_resources(ctx: &egui::Context) {
    install_fonts(ctx);
    windows::install_images(ctx);
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "iosevka".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(EDITOR_FONT)),
    );
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .insert(0, "iosevka".to_owned());
    ctx.set_fonts(fonts);
}
