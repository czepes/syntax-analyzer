#[derive(Clone, Copy)]
enum Symbol {
    Char(char),
    Digit,
    IdentifierStart,
    IdentifierTail,
}

impl Symbol {
    fn matches(self, character: char) -> bool {
        match self {
            Self::Char(expected) => character == expected,
            Self::Digit => character.is_ascii_digit(),
            Self::IdentifierStart => character == '_' || character.is_ascii_alphabetic(),
            Self::IdentifierTail => character == '_' || character.is_ascii_alphanumeric(),
        }
    }

    fn description(self) -> String {
        match self {
            Self::Char(character) => format!("'{character}'"),
            Self::Digit => "цифра 0–9".into(),
            Self::IdentifierStart => "буква A–Z, a–z или '_'".into(),
            Self::IdentifierTail => "буква A–Z, a–z, цифра 0–9 или '_'".into(),
        }
    }
}

pub(super) struct State(&'static [(Symbol, &'static State)]);

impl State {
    pub(super) fn next(&self, character: char) -> Option<&'static State> {
        self.0
            .iter()
            .find(|(symbol, _)| symbol.matches(character))
            .map(|(_, next)| *next)
    }

    pub(super) fn is_final(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn expected(&self) -> String {
        self.0
            .iter()
            .map(|(symbol, _)| symbol.description())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

use Symbol::{Char, Digit, IdentifierStart, IdentifierTail};

pub(super) static START: State = State(&[(Char('c'), &CONST_O)]);
static CONST_O: State = State(&[(Char('o'), &CONST_N)]);
static CONST_N: State = State(&[(Char('n'), &CONST_S)]);
static CONST_S: State = State(&[(Char('s'), &CONST_T)]);
static CONST_T: State = State(&[(Char('t'), &SPACE)]);
static SPACE: State = State(&[(Char(' '), &ID)]);
static ID: State = State(&[(IdentifierStart, &ID_REM)]);
static ID_REM: State = State(&[(IdentifierTail, &ID_REM), (Char(':'), &TYPE)]);
static TYPE: State = State(&[(Char('f'), &TYPE_WIDTH)]);
static TYPE_WIDTH: State = State(&[(Char('3'), &TYPE_TWO), (Char('6'), &TYPE_FOUR)]);
static TYPE_TWO: State = State(&[(Char('2'), &ASSIGN)]);
static TYPE_FOUR: State = State(&[(Char('4'), &ASSIGN)]);
static ASSIGN: State = State(&[(Char('='), &NUMBER)]);
static NUMBER: State = State(&[(Char('-'), &AFTER_MINUS), (Digit, &INT)]);
static AFTER_MINUS: State = State(&[(Digit, &INT)]);
static INT: State = State(&[
    (Digit, &INT),
    (Char('.'), &AFTER_DOT),
    (Char('e'), &EXPONENT),
    (Char('E'), &EXPONENT),
    (Char('f'), &SUFFIX_WIDTH),
]);
static AFTER_DOT: State = State(&[(Digit, &FRACTION), (Char(';'), &DONE)]);
static FRACTION: State = State(&[
    (Digit, &FRACTION),
    (Char('e'), &EXPONENT),
    (Char('E'), &EXPONENT),
    (Char('f'), &SUFFIX_WIDTH),
    (Char(';'), &DONE),
]);
static EXPONENT: State = State(&[
    (Char('+'), &EXP_SIGN),
    (Char('-'), &EXP_SIGN),
    (Digit, &EXP_POWER),
]);
static EXP_SIGN: State = State(&[(Digit, &EXP_POWER)]);
static EXP_POWER: State = State(&[
    (Digit, &EXP_POWER),
    (Char('f'), &SUFFIX_WIDTH),
    (Char(';'), &DONE),
]);
static SUFFIX_WIDTH: State = State(&[(Char('3'), &SUFFIX_TWO), (Char('6'), &SUFFIX_FOUR)]);
static SUFFIX_TWO: State = State(&[(Char('2'), &END)]);
static SUFFIX_FOUR: State = State(&[(Char('4'), &END)]);
static END: State = State(&[(Char(';'), &DONE)]);
static DONE: State = State(&[]);
