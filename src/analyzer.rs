//! Синтаксический анализ объявлений по автоматной грамматике G[Def].
//! Нейтрализация Айронса пропускает недопустимый фрагмент, сохраняя состояние.
//! GUI знает только про `analyze` и `Message`.

mod input;
mod machine;

use input::Input;
use machine::{START, State};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Info,
    Error,
}

/// Одно сообщение в области результатов.
/// Если заданы `line`/`col` (нумерация с 1), щелчок по сообщению
/// переносит курсор редактора в эту позицию и выделяет `len` символов.
#[derive(Clone)]
pub struct Message {
    pub kind: Kind,
    pub line: Option<usize>,
    pub col: Option<usize>,
    pub len: usize,
    pub text: String,
}

impl Message {
    pub fn info(text: impl Into<String>) -> Self {
        Self::plain(Kind::Info, text)
    }

    pub fn error_plain(text: impl Into<String>) -> Self {
        Self::plain(Kind::Error, text)
    }

    fn plain(kind: Kind, text: impl Into<String>) -> Self {
        Self {
            kind,
            line: None,
            col: None,
            len: 0,
            text: text.into(),
        }
    }

    pub fn error(line: usize, col: usize, len: usize, text: impl Into<String>) -> Self {
        Self {
            kind: Kind::Error,
            line: Some(line),
            col: Some(col),
            len,
            text: text.into(),
        }
    }
}

/// Проверяет последовательность объявлений, не изменяя исходный текст.
pub fn analyze(source: &str) -> Vec<Message> {
    Parser::new(source).run()
}

struct Parser<'a> {
    source: &'a str,
    input: Input<'a>,
    messages: Vec<Message>,
    valid: usize,
    recovered: usize,
}

impl<'a> Parser<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            input: Input::new(source),
            messages: Vec::new(),
            valid: 0,
            recovered: 0,
        }
    }

    fn run(mut self) -> Vec<Message> {
        self.input.skip_whitespace();
        if self.input.peek().is_none() {
            self.report_eof(&START);
        }
        while self.input.peek().is_some() {
            self.declaration();
            self.input.skip_whitespace();
        }
        self.messages.push(Message::info(format!(
            "Синтаксический анализ завершён: объявлений без ошибок — {}; после нейтрализации — {}; ошибок — {}.",
            self.valid,
            self.recovered,
            self.messages.len(),
        )));
        self.messages
    }

    fn declaration(&mut self) {
        let errors_before = self.messages.len();
        let mut state = &START;
        while !state.is_final() {
            let Some(character) = self.input.peek() else {
                self.report_eof(state);
                return;
            };
            if let Some(next) = state.next(character) {
                self.input.advance();
                state = next;
            } else {
                self.skip_invalid(state);
            }
        }
        if self.messages.len() == errors_before {
            self.valid += 1;
        } else {
            self.recovered += 1;
        }
    }

    fn skip_invalid(&mut self, state: &State) {
        let start = self.input.position;
        while self
            .input
            .peek()
            .is_some_and(|character| state.next(character).is_none())
        {
            self.input.advance();
        }
        let end = self.input.position;
        let fragment = &self.source[start.byte..end.byte];
        self.messages.push(Message::error(
            start.line,
            start.column,
            end.character - start.character,
            format!(
                "Пропущен недопустимый фрагмент {fragment:?}; ожидалось: {}.",
                state.expected(),
            ),
        ));
    }

    fn report_eof(&mut self, state: &State) {
        let position = self.input.position;
        self.messages.push(Message::error(
            position.line,
            position.column,
            0,
            format!("Неожиданный конец ввода; ожидалось: {}.", state.expected()),
        ));
    }
}
