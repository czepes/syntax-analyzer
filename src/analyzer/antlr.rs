use std::{
    ops::Range,
    sync::{Arc, Mutex},
};

mod diagnostics;
mod generated;

#[cfg(test)]
mod tests;

use antlr4_runtime::{ErrorListener, Recognizer, SyntaxErrorEvent};
use generated::{real_const_lexer::RealConstLexer, real_const_parser};

use super::Message;

struct Diagnostic {
    line: usize,
    column: usize,
    span: Option<Range<usize>>,
    text: String,
}

#[derive(Clone, Default)]
struct Diagnostics(Arc<Mutex<Vec<Diagnostic>>>);

impl<R: Recognizer + ?Sized> ErrorListener<R> for Diagnostics {
    fn syntax_error(&mut self, recognizer: &R, event: &SyntaxErrorEvent<'_>) {
        self.0
            .lock()
            .expect("ANTLR diagnostics lock")
            .push(Diagnostic {
                line: event.line,
                column: event.column,
                span: event.span.clone(),
                text: diagnostics::format(event, recognizer.vocabulary()),
            });
    }
}

pub(super) fn analyze(source: &str) -> Vec<Message> {
    let diagnostics = Diagnostics::default();
    let result = real_const_parser::parse_validated(
        source,
        |input| {
            let mut lexer = RealConstLexer::new(input);
            lexer.remove_error_listeners();
            lexer.add_error_listener(diagnostics.clone());
            lexer
        },
        |parser| {
            parser.remove_error_listeners();
            parser.add_error_listener(diagnostics.clone());
            parser.document()
        },
    );
    let mut messages: Vec<_> = diagnostics
        .0
        .lock()
        .expect("ANTLR diagnostics lock")
        .drain(..)
        .map(|diagnostic| {
            let len = diagnostic
                .span
                .and_then(|span| source.get(span))
                .map_or(0, |text| text.chars().count());
            Message::error(
                diagnostic.line,
                diagnostic.column + 1,
                len,
                format!("ANTLR: {}", diagnostic.text),
            )
        })
        .collect();
    if let Err(error) = result
        && messages.is_empty()
    {
        messages.push(Message::error_plain(format!("ANTLR: {error}")));
    }
    messages.push(Message::info(format!(
        "ANTLR: Синтаксический анализ завершён: ошибок — {}.",
        messages.len()
    )));
    messages
}
