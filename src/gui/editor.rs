mod highlight;

use eframe::egui::{
    self, FontId, Id, Label, RichText, TextEdit,
    text::{CCursor, CCursorRange},
};

use super::{
    App,
    document::{byte_index, line_col, selection_bounds},
};

const EDITOR_ID: &str = "editor";

impl App {
    pub(super) fn selection(&self) -> (usize, usize) {
        selection_bounds(&self.document.text, self.sel.get())
    }

    pub(super) fn replace_selection(&mut self, ctx: &egui::Context, replacement: &str) {
        let (start, end) = self.selection();
        let byte_start = byte_index(&self.document.text, start);
        let byte_end = byte_index(&self.document.text, end);
        self.document
            .text
            .replace_range(byte_start..byte_end, replacement);
        let cursor = start + replacement.chars().count();
        self.set_selection(ctx, cursor, cursor);
    }

    pub(super) fn selected_text(&self) -> String {
        let (start, end) = self.selection();
        self.document.text
            [byte_index(&self.document.text, start)..byte_index(&self.document.text, end)]
            .to_string()
    }

    pub(super) fn put_clipboard(&mut self, ctx: &egui::Context, text: String) {
        let copied = self
            .clipboard
            .as_mut()
            .map(|clipboard| clipboard.set_text(text.clone()).is_ok())
            .unwrap_or(false);
        if !copied {
            ctx.copy_text(text);
        }
    }

    pub(super) fn editor_id() -> Id {
        Id::unique(EDITOR_ID)
    }

    pub(super) fn set_selection(&self, ctx: &egui::Context, start: usize, end: usize) {
        self.sel.set((start, end));
        let id = Self::editor_id();
        let mut state = TextEdit::load_state(ctx, id).unwrap_or_default();
        state.cursor.set_char_range(Some(CCursorRange::two(
            CCursor::new(start),
            CCursor::new(end),
        )));
        state.store(ctx, id);
        ctx.memory_mut(|memory| memory.request_focus(id));
    }

    pub(super) fn jump_to(
        &self,
        ctx: &egui::Context,
        target_line: usize,
        target_column: usize,
        length: usize,
    ) {
        let mut index = 0;
        for (line_index, line) in self.document.text.split('\n').enumerate() {
            if line_index + 1 == target_line {
                index += target_column.saturating_sub(1).min(line.chars().count());
                break;
            }
            index += line.chars().count() + 1;
        }

        let document_length = self.document.text.chars().count();
        let start = index.min(document_length);
        self.set_selection(ctx, start, (start + length).min(document_length));
    }

    pub(super) fn editor(&mut self, ui: &mut egui::Ui) {
        let font_size = self.editor_font;
        let font = FontId::monospace(font_size);
        let dark_mode = ui.visuals().dark_mode;
        let row_height = ui.fonts_mut(|fonts| fonts.row_height(&font));
        let visible_rows = ((ui.available_height() / row_height) as usize).max(5);
        let line_count = self.document.text.split('\n').count().max(1);
        let line_number_digits = line_count.to_string().len().max(2);
        let line_numbers = (1..=line_count)
            .map(|line| format!("{line:>line_number_digits$}"))
            .collect::<Vec<_>>()
            .join("\n");
        let line_number_width =
            ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0')) * (line_number_digits as f32 + 1.0);
        let editor_width = (ui.available_width() - line_number_width - 12.0).max(100.0);

        let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _wrap_width: f32| {
            ui.fonts_mut(|fonts| {
                fonts.layout_job(highlight::layout(
                    text.as_str(),
                    FontId::monospace(font_size),
                    dark_mode,
                ))
            })
        };

        let selection = &self.sel;
        let text_for_paint = self.document.text.clone();
        let mut output = None;
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.add(
                        Label::new(
                            RichText::new(line_numbers)
                                .font(font.clone())
                                .color(ui.visuals().weak_text_color()),
                        )
                        .selectable(false),
                    );
                    output = Some(
                        TextEdit::multiline(&mut self.document.text)
                            .id(Self::editor_id())
                            .font(font.clone())
                            .desired_width(editor_width)
                            .desired_rows(visible_rows)
                            .lock_focus(true)
                            .frame(egui::Frame::NONE)
                            .layouter(&mut layouter)
                            .show(ui),
                    );
                    if let Some(editor_output) = output.as_ref() {
                        let focused = ui.memory(|memory| memory.has_focus(Self::editor_id()));
                        if let Some(cursor_range) = editor_output.cursor_range.as_ref() {
                            let (primary, secondary) =
                                (cursor_range.primary.index.0, cursor_range.secondary.index.0);
                            selection.set((primary.min(secondary), primary.max(secondary)));
                        } else if !focused {
                            paint_inactive_selection(
                                ui,
                                editor_output,
                                &text_for_paint,
                                selection.get(),
                                font_size,
                            );
                        }
                    }
                });
            });

        if let Some(cursor_range) = output.and_then(|editor_output| editor_output.cursor_range) {
            self.cursor_pos = line_col(&self.document.text, cursor_range.primary.index.0);
        }
    }
}

/// Рисует выделение, пока редактор не в фокусе (egui в этом случае его скрывает).
fn paint_inactive_selection(
    ui: &egui::Ui,
    output: &egui::text_edit::TextEditOutput,
    text: &str,
    (start, end): (usize, usize),
    font_size: f32,
) {
    if start >= end {
        return;
    }

    let color = ui.visuals().selection.bg_fill.gamma_multiply(0.45);
    let mut line_start = 0;
    for line in text.split('\n') {
        let line_length = line.chars().count();
        let line_end = line_start + line_length;
        let selection_start = start.max(line_start);
        let selection_end = end.min(line_end + 1);
        if selection_start < selection_end {
            let start_rect = output.galley.pos_from_cursor(CCursor::new(selection_start));
            let end_cursor = output
                .galley
                .pos_from_cursor(CCursor::new(selection_end.min(line_end)));
            let mut end_x = end_cursor.min.x;
            if selection_end > line_end {
                end_x += font_size * 0.4;
            }
            let rect = egui::Rect::from_min_max(
                egui::pos2(start_rect.min.x, start_rect.min.y),
                egui::pos2(end_x.max(start_rect.min.x + 1.0), start_rect.max.y),
            )
            .translate(output.galley_pos.to_vec2());
            ui.painter().rect_filled(rect, 0.0, color);
        }

        line_start = line_end + 1;
        if line_start > end {
            break;
        }
    }
}
