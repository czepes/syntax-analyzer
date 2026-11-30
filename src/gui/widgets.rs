use eframe::egui::{self, Align, Label, Layout, RichText, Sense};

use crate::analyzer::{Kind, Message};

use super::{
    App, EDITOR_FONT_MAX, EDITOR_FONT_MIN, OUTPUT_FONT_MAX, OUTPUT_FONT_MIN,
    actions::{Action, EditAction, FileAction, ViewAction},
    windows::InfoTopic,
};

impl App {
    pub(super) fn menu_bar(&self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("Файл", |ui| {
                menu_items(
                    ui,
                    actions,
                    &[
                        ("Создать", "Ctrl+N", Action::File(FileAction::New)),
                        ("Открыть", "Ctrl+O", Action::File(FileAction::Open)),
                        ("Сохранить", "Ctrl+S", Action::File(FileAction::Save)),
                        (
                            "Сохранить как",
                            "Ctrl+Shift+S",
                            Action::File(FileAction::SaveAs),
                        ),
                    ],
                );
                ui.separator();
                menu_item(
                    ui,
                    actions,
                    "Выход",
                    "Ctrl+Q",
                    Action::File(FileAction::Exit),
                );
            });
            ui.menu_button("Правка", |ui| {
                menu_items(
                    ui,
                    actions,
                    &[
                        ("Отменить", "Ctrl+Z", Action::Edit(EditAction::Undo)),
                        ("Повторить", "Ctrl+Y", Action::Edit(EditAction::Redo)),
                    ],
                );
                ui.separator();
                menu_items(
                    ui,
                    actions,
                    &[
                        ("Вырезать", "Ctrl+X", Action::Edit(EditAction::Cut)),
                        ("Копировать", "Ctrl+C", Action::Edit(EditAction::Copy)),
                        ("Вставить", "Ctrl+V", Action::Edit(EditAction::Paste)),
                        ("Удалить", "Del", Action::Edit(EditAction::Delete)),
                    ],
                );
                ui.separator();
                menu_item(
                    ui,
                    actions,
                    "Выделить все",
                    "Ctrl+A",
                    Action::Edit(EditAction::SelectAll),
                );
            });
            ui.menu_button("Текст", |ui| {
                for topic in InfoTopic::ALL {
                    menu_item(
                        ui,
                        actions,
                        topic.content().0,
                        "",
                        Action::View(ViewAction::Info(topic)),
                    );
                }
            });
            if ui.button("Пуск").clicked() {
                actions.push(Action::Run);
            }
            ui.menu_button("Справка", |ui| {
                menu_items(
                    ui,
                    actions,
                    &[
                        ("Вызов справки", "F1", Action::View(ViewAction::Help)),
                        ("О программе", "", Action::View(ViewAction::About)),
                    ],
                );
            });
        });
    }

    pub(super) fn toolbar(&self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            toolbar_buttons(
                ui,
                actions,
                &[
                    ("\u{f016}", "Создать", true, Action::File(FileAction::New)),
                    ("\u{f115}", "Открыть", true, Action::File(FileAction::Open)),
                    (
                        "\u{f0c7}",
                        "Сохранить",
                        true,
                        Action::File(FileAction::Save),
                    ),
                ],
            );
            ui.separator();
            toolbar_buttons(
                ui,
                actions,
                &[
                    (
                        "\u{f0e2}",
                        "Отменить",
                        self.document.can_undo(),
                        Action::Edit(EditAction::Undo),
                    ),
                    (
                        "\u{f01e}",
                        "Повторить",
                        self.document.can_redo(),
                        Action::Edit(EditAction::Redo),
                    ),
                    (
                        "\u{f0c5}",
                        "Копировать",
                        true,
                        Action::Edit(EditAction::Copy),
                    ),
                    ("\u{f0c4}", "Вырезать", true, Action::Edit(EditAction::Cut)),
                    (
                        "\u{f0ea}",
                        "Вставить",
                        true,
                        Action::Edit(EditAction::Paste),
                    ),
                ],
            );
            ui.separator();
            toolbar_buttons(
                ui,
                actions,
                &[
                    ("\u{f04b}", "Пуск", true, Action::Run),
                    (
                        "\u{f059}",
                        "Вызов справки",
                        true,
                        Action::View(ViewAction::Help),
                    ),
                    (
                        "\u{f05a}",
                        "О программе",
                        true,
                        Action::View(ViewAction::About),
                    ),
                ],
            );
        });
    }

    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    Label::new(format!(
                        "Строка: {}, столбец: {}",
                        self.cursor_pos.0, self.cursor_pos.1
                    ))
                    .truncate(),
                );
                ui.separator();
                status_label(ui, &self.status);
            });
            let path = self
                .document
                .path
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "Новый документ".into());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                self.font_controls(ui);
                ui.separator();
                status_label(ui, &format!("Файл: {path}"));
            });
        });
    }

    fn font_controls(&mut self, ui: &mut egui::Ui) {
        ui.add(
            egui::DragValue::new(&mut self.output_font)
                .range(OUTPUT_FONT_MIN..=OUTPUT_FONT_MAX)
                .suffix(" pt"),
        );
        ui.label("вывод:");
        ui.separator();
        ui.add(
            egui::DragValue::new(&mut self.editor_font)
                .range(EDITOR_FONT_MIN..=EDITOR_FONT_MAX)
                .suffix(" pt"),
        );
        ui.label("редактор:");
        ui.label("Размер шрифта —");
    }

    pub(super) fn output_panel(&self, ui: &mut egui::Ui) -> Option<(usize, usize, usize)> {
        let mut jump = None;
        egui::Panel::bottom("output")
            .resizable(true)
            .min_size(60.0)
            .default_size(180.0)
            .show(ui, |ui| {
                jump = self.output_area(ui);
            });
        jump
    }

    fn output_area(&self, ui: &mut egui::Ui) -> Option<(usize, usize, usize)> {
        let mut jump = None;
        ui.label(RichText::new("Результаты работы").strong());
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new("messages")
                    .striped(true)
                    .num_columns(4)
                    .spacing([14.0, 4.0])
                    .show(ui, |ui| {
                        for heading in ["№", "Строка", "Столбец", "Сообщение"]
                        {
                            ui.label(RichText::new(heading).strong().size(self.output_font));
                        }
                        ui.end_row();
                        for (index, message) in self.messages.iter().enumerate() {
                            if message_row(ui, index, message, self.output_font) {
                                jump = Some((
                                    message.line.unwrap_or(1),
                                    message.col.unwrap_or(1),
                                    message.len,
                                ));
                            }
                        }
                    });
            });
        jump
    }
}

fn status_label(ui: &mut egui::Ui, text: &str) {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(Label::new(text).truncate()).on_hover_text(text);
        },
    );
}

fn menu_items(ui: &mut egui::Ui, actions: &mut Vec<Action>, items: &[(&str, &str, Action)]) {
    for &(label, shortcut, action) in items {
        menu_item(ui, actions, label, shortcut, action);
    }
}

fn menu_item(
    ui: &mut egui::Ui,
    actions: &mut Vec<Action>,
    label: &str,
    shortcut: &str,
    action: Action,
) {
    let mut button = egui::Button::new(label);
    if !shortcut.is_empty() {
        button = button.shortcut_text(shortcut);
    }
    if ui.add(button).clicked() {
        actions.push(action);
        ui.close();
    }
}

fn toolbar_buttons(
    ui: &mut egui::Ui,
    actions: &mut Vec<Action>,
    buttons: &[(&str, &str, bool, Action)],
) {
    for &(icon, tooltip, enabled, action) in buttons {
        let button = egui::Button::new(
            RichText::new(icon)
                .size(18.0)
                .family(egui::FontFamily::Monospace),
        )
        .min_size(egui::vec2(32.0, 28.0));
        if ui
            .add_enabled(enabled, button)
            .on_hover_text(tooltip)
            .clicked()
        {
            actions.push(action);
        }
    }
}

fn message_row(ui: &mut egui::Ui, index: usize, message: &Message, font_size: f32) -> bool {
    let color = match message.kind {
        Kind::Error => egui::Color32::from_rgb(220, 70, 70),
        Kind::Info => ui.visuals().text_color(),
    };
    let position = |value: Option<usize>| value.map(|value| value.to_string()).unwrap_or_default();
    let mut clicked = false;
    for text in [
        (index + 1).to_string(),
        position(message.line),
        position(message.col),
        message.text.clone(),
    ] {
        let response = ui.add(
            Label::new(RichText::new(text).size(font_size).color(color)).sense(Sense::click()),
        );
        if message.line.is_some() {
            clicked |= response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked();
        }
    }
    ui.end_row();
    clicked
}
