use std::{fs, path::PathBuf};

use eframe::egui::{self, ViewportCommand};
use egui_file_dialog::DialogState;

use crate::analyzer::Message;

use super::App;

#[derive(Clone, PartialEq)]
pub(super) enum Pending {
    New,
    Open,
    OpenPath(PathBuf),
    Exit,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Purpose {
    Open,
    SaveAs,
}

impl App {
    pub(super) fn set_document(
        &mut self,
        ctx: &egui::Context,
        text: String,
        path: Option<PathBuf>,
    ) {
        self.document.reset(text, path);
        self.messages.clear();
        self.diagnostics.reset(&self.document.text, &[]);
        self.set_selection(ctx, 0, 0);
    }

    pub(super) fn load(&mut self, ctx: &egui::Context, path: PathBuf) {
        match fs::read_to_string(&path) {
            Ok(text) => {
                self.status = format!("Открыт файл: {}", path.display());
                self.set_document(ctx, text.replace("\r\n", "\n"), Some(path));
            }
            Err(error) => self.messages.push(Message::error_plain(format!(
                "Не удалось открыть файл: {error}"
            ))),
        }
    }

    pub(super) fn write_to(&mut self, path: PathBuf) -> bool {
        match fs::write(&path, &self.document.text) {
            Ok(()) => {
                self.status = format!("Сохранено: {}", path.display());
                self.document.mark_saved(path);
                true
            }
            Err(error) => {
                self.messages.push(Message::error_plain(format!(
                    "Не удалось сохранить файл: {error}"
                )));
                false
            }
        }
    }

    pub(super) fn start_save_as(&mut self, after: Option<Pending>) {
        self.after_save = after;
        self.purpose = Some(Purpose::SaveAs);
        self.dialog.save_file();
    }

    /// true — файл записан сразу; false — открыт диалог или была ошибка.
    pub(super) fn save(&mut self, after: Option<Pending>) -> bool {
        match self.document.path.clone() {
            Some(path) => self.write_to(path),
            None => {
                self.start_save_as(after);
                false
            }
        }
    }

    /// Выполнить действие, но сначала предложить сохранить изменения.
    pub(super) fn request(&mut self, ctx: &egui::Context, pending: Pending) {
        if self.document.is_modified() {
            self.pending = Some(pending);
        } else {
            self.execute(ctx, pending);
        }
    }

    pub(super) fn execute(&mut self, ctx: &egui::Context, pending: Pending) {
        match pending {
            Pending::New => self.set_document(ctx, String::new(), None),
            Pending::Open => {
                self.purpose = Some(Purpose::Open);
                self.dialog.pick_file();
            }
            Pending::OpenPath(path) => self.load(ctx, path),
            Pending::Exit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    pub(super) fn process_dropped_file(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|input| input.raw.dropped_files.clone());
        if let Some(path) = dropped
            .into_iter()
            .next()
            .map(|file| file.path().to_path_buf())
        {
            self.request(ctx, Pending::OpenPath(path));
        }
    }

    pub(super) fn complete_file_dialog(&mut self, ctx: &egui::Context, path: PathBuf) {
        match self.purpose.take() {
            Some(Purpose::Open) => self.load(ctx, path),
            Some(Purpose::SaveAs) if self.write_to(path) => {
                if let Some(next) = self.after_save.take() {
                    self.execute(ctx, next);
                }
            }
            _ => {}
        }
    }

    pub(super) fn process_file_dialog(&mut self, ctx: &egui::Context) {
        self.dialog.update(ctx);
        if let Some(path) = self.dialog.take_picked() {
            self.complete_file_dialog(ctx, path);
        } else if self.purpose.is_some() && matches!(self.dialog.state(), DialogState::Cancelled) {
            self.purpose = None;
            self.after_save = None;
        }
    }
}
