use std::path::PathBuf;

const HISTORY_LIMIT: usize = 500;

enum HistoryDirection {
    Undo,
    Redo,
}

#[derive(Default)]
pub(super) struct Document {
    pub(super) text: String,
    pub(super) path: Option<PathBuf>,
    saved_text: String,
    last_recorded_text: String,
    undo: Vec<String>,
    redo: Vec<String>,
}

impl Document {
    pub(super) fn reset(&mut self, text: String, path: Option<PathBuf>) {
        *self = Self {
            saved_text: text.clone(),
            last_recorded_text: text.clone(),
            text,
            path,
            ..Self::default()
        };
    }

    pub(super) fn is_modified(&self) -> bool {
        self.text != self.saved_text
    }

    pub(super) fn name(&self) -> String {
        self.path
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Новый документ".into())
    }

    pub(super) fn mark_saved(&mut self, path: PathBuf) {
        self.saved_text = self.text.clone();
        self.path = Some(path);
    }

    pub(super) fn record_change(&mut self) {
        if self.text == self.last_recorded_text {
            return;
        }

        self.undo.push(std::mem::replace(
            &mut self.last_recorded_text,
            self.text.clone(),
        ));
        if self.undo.len() > HISTORY_LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub(super) fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub(super) fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub(super) fn undo(&mut self) -> Option<usize> {
        self.navigate_history(HistoryDirection::Undo)
    }

    pub(super) fn redo(&mut self) -> Option<usize> {
        self.navigate_history(HistoryDirection::Redo)
    }

    fn navigate_history(&mut self, direction: HistoryDirection) -> Option<usize> {
        let (source, destination) = match direction {
            HistoryDirection::Undo => (&mut self.undo, &mut self.redo),
            HistoryDirection::Redo => (&mut self.redo, &mut self.undo),
        };
        let text = source.pop()?;
        let cursor = common_prefix_chars(&self.text, &text);
        self.last_recorded_text = text.clone();
        destination.push(std::mem::replace(&mut self.text, text));
        Some(cursor)
    }
}

pub(super) fn selection_bounds(text: &str, (start, end): (usize, usize)) -> (usize, usize) {
    let length = text.chars().count();
    (start.min(length), end.min(length))
}

pub(super) fn byte_index(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map(|(byte_index, _)| byte_index)
        .unwrap_or(text.len())
}

pub(super) fn char_offset(text: &str, target_line: usize, target_column: usize) -> usize {
    let mut index = 0;
    for (line_index, line) in text.split('\n').enumerate() {
        if line_index + 1 == target_line {
            return index + target_column.saturating_sub(1).min(line.chars().count());
        }
        index += line.chars().count() + 1;
    }
    text.chars().count()
}

pub(super) fn line_col(text: &str, char_index: usize) -> (usize, usize) {
    let (mut line, mut column) = (1, 1);
    for character in text.chars().take(char_index) {
        if character == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    (line, column)
}

fn common_prefix_chars(left: &str, right: &str) -> usize {
    left.chars()
        .zip(right.chars())
        .take_while(|(left, right)| left == right)
        .count()
}

#[cfg(test)]
mod tests {
    use super::{Document, byte_index, common_prefix_chars, line_col, selection_bounds};

    #[test]
    fn character_offset_clamps_columns_and_missing_lines() {
        for (line, column, expected) in [(1, 1, 0), (2, 2, 3), (2, 99, 6), (99, 1, 6), (1, 0, 0)] {
            assert_eq!(super::char_offset("λ\nёжик", line, column), expected);
        }
        assert_eq!(super::char_offset("", 1, 1), 0);
        assert_eq!(super::char_offset("λ\n", 2, 1), 2);
    }

    #[test]
    fn byte_index_uses_character_offsets_and_clamps_to_end() {
        assert_eq!(byte_index("ёж", 0), 0);
        assert_eq!(byte_index("ёж", 1), 2);
        assert_eq!(byte_index("ёж", 8), 4);
        assert_eq!(byte_index("", 1), 0);
    }

    #[test]
    fn line_col_counts_unicode_characters_and_line_breaks() {
        assert_eq!(line_col("λ\nтест", 0), (1, 1));
        assert_eq!(line_col("λ\nтест", 1), (1, 2));
        assert_eq!(line_col("λ\nтест", 2), (2, 1));
        assert_eq!(line_col("λ\nтест", 3), (2, 2));
        assert_eq!(line_col("λ\nтест", 99), (2, 5));
        assert_eq!(line_col("", 0), (1, 1));
    }

    #[test]
    fn common_prefix_counts_characters() {
        assert_eq!(common_prefix_chars("λabc", "λxyz"), 1);
        assert_eq!(common_prefix_chars("", "λxyz"), 0);
        assert_eq!(common_prefix_chars("ёж", "ёжик"), 2);
    }

    #[test]
    fn selection_bounds_clamp_to_document_length() {
        assert_eq!(selection_bounds("abc", (2, 10)), (2, 3));
        assert_eq!(selection_bounds("ёж", (1, 8)), (1, 2));
        assert_eq!(selection_bounds("", (1, 8)), (0, 0));
    }

    #[test]
    fn saving_changes_modified_state_without_resetting_history() {
        let mut document = Document {
            text: "edited".into(),
            ..Document::default()
        };
        document.record_change();
        document.mark_saved("example.rs".into());
        assert!(!document.is_modified());
        assert_eq!(document.name(), "example.rs");
        assert!(document.can_undo());
        assert_eq!(document.undo(), Some(0));
        assert!(document.is_modified());
        assert!(document.can_redo());
        document.redo();
        assert!(!document.is_modified());
    }
}
