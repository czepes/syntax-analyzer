use std::{iter::Peekable, str::Chars};

#[derive(Clone, Copy)]
pub(super) struct Position {
    pub(super) byte: usize,
    pub(super) line: usize,
    pub(super) column: usize,
}

pub(super) struct Input<'a> {
    characters: Peekable<Chars<'a>>,
    pub(super) position: Position,
}

impl<'a> Input<'a> {
    pub(super) fn new(source: &'a str) -> Self {
        Self {
            characters: source.chars().peekable(),
            position: Position {
                byte: 0,
                line: 1,
                column: 1,
            },
        }
    }

    pub(super) fn peek(&mut self) -> Option<char> {
        self.characters.peek().copied()
    }

    pub(super) fn advance(&mut self) {
        let character = self.characters.next().expect("input character before EOF");
        self.position.byte += character.len_utf8();
        if character == '\n' {
            self.position.line += 1;
            self.position.column = 1;
        } else {
            self.position.column += 1;
        }
    }

    pub(super) fn skip_separators(&mut self) {
        loop {
            self.skip_whitespace();
            if !self.characters.clone().take(2).eq(['/', '/']) {
                break;
            }
            while self.peek().is_some_and(|character| character != '\n') {
                self.advance();
            }
        }
    }

    fn skip_whitespace(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.advance();
        }
    }
}
