use eframe::egui::{self, Align, Label, Layout, RichText, Sense};
use unicode_segmentation::UnicodeSegmentation;

#[cfg(test)]
#[path = "tests/truncation.rs"]
mod tests;

use crate::analyzer::{Kind, Message, ParserKind};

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

    pub(super) fn parser_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Парсер:");
            ui.selectable_value(&mut self.parser, ParserKind::Fsm, "FSM")
                .on_hover_text("Конечный автомат с нейтрализацией ошибок методом Айронса");
            ui.selectable_value(&mut self.parser, ParserKind::Antlr, "ANTLR")
                .on_hover_text("Сгенерированный parser и antlr-rust-runtime 0.30.0");
        });
    }

    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui) {
        let frame = egui::Frame::side_top_panel(ui.style());
        let margins = frame.total_margin().sum();
        let single_row = ui.available_width() - margins.x >= 900.0;
        let row_height = ui.spacing().interact_size.y.max(
            ui.text_style_height(&egui::TextStyle::Button) + 2.0 * ui.spacing().button_padding.y,
        );
        let height = if single_row {
            row_height
        } else {
            2.0 * row_height + 2.0 * ui.spacing().item_spacing.y + 1.0
        };
        egui::Panel::bottom("status")
            .frame(frame)
            .exact_size(height + margins.y)
            .show(ui, |ui| {
                let position = format!(
                    "Строка: {}, столбец: {}",
                    self.cursor_pos.0, self.cursor_pos.1
                );
                let document_path = self
                    .document
                    .path
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "Новый документ".into());
                if !single_row {
                    ui.horizontal(|ui| {
                        ui.add(Label::new(&position).truncate());
                        ui.separator();
                        status_label(ui, &self.status, false);
                    });
                    ui.add(egui::Separator::default().horizontal().spacing(1.0));
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    self.font_controls(ui);
                    ui.separator();
                    if single_row {
                        ui.allocate_ui_with_layout(
                            ui.available_size(),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.add(Label::new(&position).truncate());
                                ui.separator();
                                ui.columns(2, |columns| {
                                    columns[0]
                                        .with_layout(Layout::left_to_right(Align::Center), |ui| {
                                            status_label(ui, &document_path, true)
                                        });
                                    columns[1].with_layout(
                                        Layout::left_to_right(Align::Center),
                                        |ui| {
                                            ui.separator();
                                            status_label(ui, &self.status, false);
                                        },
                                    );
                                });
                            },
                        );
                    } else {
                        status_label(ui, &document_path, true);
                    }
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

    pub(super) fn output_panel(&self, ui: &mut egui::Ui) -> Option<usize> {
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

    fn output_area(&self, ui: &mut egui::Ui) -> Option<usize> {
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
                                jump = Some(index);
                            }
                        }
                    });
            });
        jump
    }
}

fn status_label(ui: &mut egui::Ui, text: &str, truncate_start: bool) {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
        Layout::left_to_right(Align::Center),
        |ui| {
            let display = if truncate_start {
                let font = egui::FontSelection::Default.resolve(ui.style());
                truncate_left(text, ui.available_width(), |candidate| {
                    ui.painter()
                        .layout_no_wrap(
                            candidate.to_owned(),
                            font.clone(),
                            ui.visuals().text_color(),
                        )
                        .size()
                        .x
                })
            } else {
                text.to_owned()
            };
            ui.add(Label::new(display).truncate()).on_hover_text(text);
        },
    );
}

fn truncate_left(text: &str, width: f32, measure: impl Fn(&str) -> f32) -> String {
    if measure(text) <= width {
        return text.to_owned();
    }
    let boundaries: Vec<_> = text
        .grapheme_indices(true)
        .map(|(index, _)| index)
        .chain(std::iter::once(text.len()))
        .collect();
    let first =
        boundaries.partition_point(|&index| measure(&format!("…{}", &text[index..])) > width);
    boundaries
        .get(first)
        .map_or_else(String::new, |&index| format!("…{}", &text[index..]))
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
