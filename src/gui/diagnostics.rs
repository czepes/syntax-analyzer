use std::ops::Range;

use crate::analyzer::{Kind, Message};

#[derive(Default)]
pub(super) struct DiagnosticHighlights {
    source: String,
    ranges: Vec<Option<Range<usize>>>,
    focused: Option<usize>,
    reveal: bool,
}

impl DiagnosticHighlights {
    pub(super) fn reset(&mut self, source: &str, messages: &[Message]) {
        self.source = source.to_owned();
        self.focused = None;
        let length = source.chars().count();
        self.ranges = messages
            .iter()
            .map(|message| {
                if message.kind != Kind::Error {
                    return None;
                }
                let start = super::document::char_offset(source, message.line?, message.col?);
                Some(start..(start + message.len).min(length))
            })
            .collect();
    }

    pub(super) fn focus(&mut self, index: usize) -> Option<Range<usize>> {
        self.focused = Some(index);
        self.reveal = true;
        self.focused_range().cloned()
    }

    pub(super) fn take_reveal(&mut self) -> Option<Range<usize>> {
        if std::mem::take(&mut self.reveal) {
            self.focused_range().cloned()
        } else {
            None
        }
    }

    pub(super) fn is_selection(&self, selection: (usize, usize)) -> bool {
        self.visible()
            .any(|range| selection == (range.start, range.end))
    }

    fn focused_range(&self) -> Option<&Range<usize>> {
        self.ranges.get(self.focused?).and_then(Option::as_ref)
    }

    pub(super) fn visible(&self) -> impl Iterator<Item = &Range<usize>> {
        self.ranges
            .iter()
            .enumerate()
            .filter(|(index, _)| self.focused.is_none_or(|focused| focused == *index))
            .filter_map(|(_, range)| range.as_ref())
    }

    pub(super) fn sync(&mut self, source: &str) {
        if self.source == source {
            return;
        }
        let before: Vec<_> = self.source.chars().collect();
        let after: Vec<_> = source.chars().collect();
        let prefix = before
            .iter()
            .zip(&after)
            .take_while(|(a, b)| a == b)
            .count();
        let suffix = before[prefix..]
            .iter()
            .rev()
            .zip(after[prefix..].iter().rev())
            .take_while(|(a, b)| a == b)
            .count();
        let removed = prefix..before.len() - suffix;
        let inserted = after.len() - prefix - suffix;
        for range in &mut self.ranges {
            *range = range
                .as_ref()
                .and_then(|range| adjust_range(range, &removed, inserted));
        }
        self.source = source.to_owned();
    }
}

fn adjust_range(
    range: &Range<usize>,
    removed: &Range<usize>,
    inserted: usize,
) -> Option<Range<usize>> {
    let touches = if removed.is_empty() || range.is_empty() {
        removed.start <= range.end && removed.end >= range.start
    } else {
        removed.start < range.end && removed.end > range.start
    };
    if touches {
        None
    } else if removed.end <= range.start {
        let start = range.start - removed.end + removed.start + inserted;
        Some(start..start + range.len())
    } else {
        Some(range.clone())
    }
}
