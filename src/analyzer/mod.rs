//! Синтаксический анализ объявлений по грамматике G[Def].
//! FSM использует нейтрализацию Айронса, ANTLR — сгенерированный parser.

mod antlr;
mod fsm;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ParserKind {
    #[default]
    Fsm,
    Antlr,
}

impl ParserKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fsm => "FSM",
            Self::Antlr => "ANTLR",
        }
    }

    pub fn analyze(self, source: &str) -> Vec<Message> {
        match self {
            Self::Fsm => fsm::analyze(source),
            Self::Antlr => antlr::analyze(source),
        }
    }
}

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
