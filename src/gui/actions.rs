use eframe::egui::{self, Key, KeyboardShortcut, Modifiers};

use super::{App, files::Pending, windows::InfoTopic};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    File(FileAction),
    Edit(EditAction),
    View(ViewAction),
    Run,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum FileAction {
    New,
    Open,
    Save,
    SaveAs,
    Exit,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum EditAction {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    SelectAll,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum ViewAction {
    Help,
    About,
    Info(InfoTopic),
    FontPlus,
    FontMinus,
    FontReset,
}

impl App {
    pub(super) fn collect_shortcuts(&self, ctx: &egui::Context) -> Vec<Action> {
        let mut actions = Vec::new();
        let command = Modifiers::COMMAND;
        let command_shift = command | Modifiers::SHIFT;
        let shortcuts = [
            (command_shift, Key::Z, Action::Edit(EditAction::Redo)),
            (command, Key::Y, Action::Edit(EditAction::Redo)),
            (command, Key::Z, Action::Edit(EditAction::Undo)),
            (command_shift, Key::S, Action::File(FileAction::SaveAs)),
            (command, Key::S, Action::File(FileAction::Save)),
            (command, Key::N, Action::File(FileAction::New)),
            (command, Key::O, Action::File(FileAction::Open)),
            (command, Key::Q, Action::File(FileAction::Exit)),
            (Modifiers::NONE, Key::F5, Action::Run),
            (Modifiers::NONE, Key::F1, Action::View(ViewAction::Help)),
            (command, Key::Equals, Action::View(ViewAction::FontPlus)),
            (command, Key::Plus, Action::View(ViewAction::FontPlus)),
            (command, Key::Minus, Action::View(ViewAction::FontMinus)),
            (command, Key::Num0, Action::View(ViewAction::FontReset)),
        ];

        ctx.input_mut(|input| {
            for (modifiers, key, action) in shortcuts {
                if input.consume_shortcut(&KeyboardShortcut::new(modifiers, key)) {
                    actions.push(action);
                }
            }
        });
        actions
    }

    pub(super) fn perform(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::File(action) => self.perform_file_action(ctx, action),
            Action::Edit(action) => self.perform_edit_action(ctx, action),
            Action::View(action) => self.perform_view_action(action),
            Action::Run => {
                self.messages = self.parser.analyze(&self.document.text);
                self.diagnostics.reset(&self.document.text, &self.messages);
                self.status = format!("Анализ выполнен ({})", self.parser.label());
            }
        }
        self.diagnostics.sync(&self.document.text);
    }

    fn perform_file_action(&mut self, ctx: &egui::Context, action: FileAction) {
        match action {
            FileAction::New => self.request(ctx, Pending::New),
            FileAction::Open => self.request(ctx, Pending::Open),
            FileAction::Save => {
                self.save(None);
            }
            FileAction::SaveAs => self.start_save_as(None),
            FileAction::Exit => self.request(ctx, Pending::Exit),
        }
    }

    fn perform_edit_action(&mut self, ctx: &egui::Context, action: EditAction) {
        match action {
            EditAction::Undo => {
                let cursor = self.document.undo();
                self.restore_cursor(ctx, cursor);
            }
            EditAction::Redo => {
                let cursor = self.document.redo();
                self.restore_cursor(ctx, cursor);
            }
            EditAction::Copy => self.copy_selection(ctx),
            EditAction::Cut => self.cut_selection(ctx),
            EditAction::Paste => self.paste_selection(ctx),
            EditAction::Delete => self.replace_selection(ctx, ""),
            EditAction::SelectAll => {
                let length = self.document.text.chars().count();
                self.set_selection(ctx, 0, length);
            }
        }
    }

    fn restore_cursor(&self, ctx: &egui::Context, cursor: Option<usize>) {
        if let Some(cursor) = cursor {
            self.set_selection(ctx, cursor, cursor);
        }
    }

    fn perform_view_action(&mut self, action: ViewAction) {
        match action {
            ViewAction::Help => self.show_help = true,
            ViewAction::About => self.show_about = true,
            ViewAction::Info(topic) => self.info_window = Some(topic),
            ViewAction::FontPlus => {
                self.editor_font = (self.editor_font + 1.0).min(super::EDITOR_FONT_MAX)
            }
            ViewAction::FontMinus => {
                self.editor_font = (self.editor_font - 1.0).max(super::EDITOR_FONT_MIN)
            }
            ViewAction::FontReset => self.editor_font = super::EDITOR_FONT_DEFAULT,
        }
    }

    fn copy_selection(&mut self, ctx: &egui::Context) {
        let selected = self.selected_text();
        if !selected.is_empty() {
            self.put_clipboard(ctx, selected);
        }
        let (start, end) = self.selection();
        self.set_selection(ctx, start, end);
    }

    fn cut_selection(&mut self, ctx: &egui::Context) {
        let selected = self.selected_text();
        if !selected.is_empty() {
            self.put_clipboard(ctx, selected);
            self.replace_selection(ctx, "");
        }
    }

    fn paste_selection(&mut self, ctx: &egui::Context) {
        if let Some(selected) = self
            .clipboard
            .as_mut()
            .and_then(|clipboard| clipboard.get_text().ok())
        {
            self.replace_selection(ctx, &selected.replace("\r\n", "\n"));
        }
    }
}
