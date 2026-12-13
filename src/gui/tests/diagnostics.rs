
#[cfg(test)]
mod tests {
    use crate::{analyzer::Message, gui::DiagnosticHighlights};

    fn ranges(highlights: &DiagnosticHighlights) -> Vec<(usize, usize)> {
        highlights
            .visible()
            .map(|range| (range.start, range.end))
            .collect()
    }

    fn highlights(text: &str, spans: &[(usize, usize, usize)]) -> DiagnosticHighlights {
        let messages: Vec<_> = spans
            .iter()
            .map(|&(line, column, length)| Message::error(line, column, length, "error"))
            .chain([Message::info("done"), Message::error_plain("file error")])
            .collect();
        let mut highlights = DiagnosticHighlights::default();
        highlights.reset(text, &messages);
        highlights
    }

    #[test]
    fn diagnostics_use_character_positions_and_preserve_eof_markers() {
        let mut marks = highlights("ёж\r\n@@\n", &[(1, 2, 1), (2, 1, 2), (3, 1, 0)]);
        assert_eq!(ranges(&marks), [(1, 2), (4, 6), (7, 7)]);
        assert!(marks.is_selection((4, 6)));
        assert!(!marks.is_selection((4, 5)));
        assert!(!marks.is_selection((1, 6)));
        assert!(!marks.is_selection((6, 4)));
        assert_eq!(marks.focus(1), Some(4..6));
        assert!(!marks.is_selection((1, 2)));
        assert_eq!(ranges(&marks), [(4, 6)]);
        assert_eq!(marks.focus(2), Some(7..7));
        assert_eq!(ranges(&marks), [(7, 7)]);
        assert_eq!(marks.focus(3), None);
        assert!(ranges(&marks).is_empty());
        assert_eq!(marks.focus(99), None);
    }

    #[test]
    fn editing_a_fragment_removes_only_its_highlight_and_does_not_resurrect_it() {
        let mut marks = highlights("ab@@cd!!ef", &[(1, 3, 2), (1, 7, 2)]);
        marks.sync("ab@cd!!ef");
        assert_eq!(ranges(&marks), [(5, 7)]);
        assert_eq!(marks.focus(0), None);
        assert!(ranges(&marks).is_empty());
        marks.sync("ab@@cd!!ef");
        assert_eq!(marks.focus(0), None);
        assert_eq!(marks.focus(1), Some(6..8));
    }

    #[test]
    fn edits_before_and_after_errors_keep_the_ranges_attached_to_unicode_text() {
        let mut marks = highlights("ёж@@\n!!", &[(1, 3, 2), (2, 1, 2)]);
        marks.sync("λёж@@\n!!");
        assert_eq!(ranges(&marks), [(3, 5), (6, 8)]);
        marks.sync("λёж@@\n!! tail");
        assert_eq!(ranges(&marks), [(3, 5)]);
        marks.sync("λёж@@\n!! tail");
        assert_eq!(ranges(&marks), [(3, 5)]);
        marks.sync("λ@@\n!! tail");
        assert_eq!(ranges(&marks), [(1, 3)]);
        marks.sync("λ@@\n!! tail!");
        assert_eq!(ranges(&marks), [(1, 3)]);
    }

    #[test]
    fn deleting_adjacent_text_does_not_edit_the_error_itself() {
        for (edited, expected) in [("ab@@d", (2, 4)), ("a@@cd", (1, 3))] {
            let mut marks = highlights("ab@@cd", &[(1, 3, 2)]);
            marks.sync(edited);
            assert_eq!(ranges(&marks), [expected]);
        }
    }

    #[test]
    fn typing_at_either_edge_or_at_eof_invalidates_the_touched_mark() {
        for edited in ["ab!@@cd", "ab@@!cd", "ab!cd", "abcd"] {
            let mut marks = highlights("ab@@cd", &[(1, 3, 2)]);
            marks.sync(edited);
            assert!(ranges(&marks).is_empty(), "{edited}");
        }
        let mut marks = highlights("abc", &[(1, 4, 0)]);
        marks.sync("λabc");
        assert_eq!(ranges(&marks), [(4, 4)]);
        marks.sync("λabcd");
        assert!(ranges(&marks).is_empty());
    }

    #[test]
    fn replacing_multiple_errors_and_deleting_eof_invalidate_all_touched_ranges() {
        let mut marks = highlights("@@abc!!", &[(1, 1, 2), (1, 6, 2), (1, 8, 0)]);
        marks.sync("new");
        assert!(ranges(&marks).is_empty());
        let mut marks = highlights("abc", &[(1, 4, 0)]);
        marks.sync("ab");
        assert!(ranges(&marks).is_empty());
    }

    #[test]
    fn focus_requests_one_reveal_at_the_current_range_and_reset_cancels_it() {
        let mut marks = highlights("ab@@cd", &[(1, 3, 2)]);
        assert_eq!(marks.take_reveal(), None);
        marks.focus(0);
        marks.sync("λab@@cd");
        assert_eq!(marks.take_reveal(), Some(3..5));
        assert_eq!(marks.take_reveal(), None);
        marks.focus(0);
        marks.sync("λabcd");
        assert_eq!(marks.take_reveal(), None);
        marks.reset("@@", &[Message::error(1, 1, 2, "error")]);
        marks.focus(0);
        marks.reset("new", &[]);
        assert_eq!(marks.take_reveal(), None);
    }

    #[test]
    fn reanalysis_restores_all_current_errors_and_document_reset_clears_them() {
        let mut marks = highlights("@@!!", &[(1, 1, 2), (1, 3, 2)]);
        marks.focus(1);
        assert_eq!(ranges(&marks), [(2, 4)]);
        marks.reset("@@!!", &[Message::error(1, 1, 4, "again")]);
        assert_eq!(ranges(&marks), [(0, 4)]);
        marks.reset("new", &[]);
        marks.sync("edited");
        assert!(ranges(&marks).is_empty());
    }
}
