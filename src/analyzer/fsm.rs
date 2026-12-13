use super::Message;
use input::Input;
use machine::{START, State};

mod input;
mod machine;

#[cfg(test)]
mod tests;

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
        self.input.skip_separators();
        if self.input.peek().is_none() {
            self.report_eof(&START);
        }
        while self.input.peek().is_some() {
            self.declaration();
            self.input.skip_separators();
        }
        self.messages.push(Message::info(format!(
            "FSM: Синтаксический анализ завершён: объявлений без ошибок — {}; после нейтрализации — {}; ошибок — {}.",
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
            fragment.chars().count(),
            format!(
                "FSM: Пропущен недопустимый фрагмент {fragment:?}; ожидалось: {}.",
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
            format!("FSM: Неожиданный конец ввода; ожидалось: {}.", state.expected()),
        ));
    }
}
