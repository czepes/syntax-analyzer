use crate::analyzer::{Kind, Message, ParserKind};

fn errors(source: &str) -> Vec<super::Message> {
    ParserKind::Antlr
        .analyze(source)
        .into_iter()
        .filter(|message| message.kind == Kind::Error)
        .collect()
}

fn assert_error(message: &Message, position: (usize, usize, usize), fragment: &str) {
    assert_eq!(
        (message.line, message.col, message.len),
        (Some(position.0), Some(position.1), position.2)
    );
    assert!(message.text.contains(fragment), "{}", message.text);
}

#[test]
fn antlr_analyzes_documents_with_the_same_boundary_rules_as_fsm() {
    for source in [
        "const point1:f32=0.001;",
        "const EXPONENT:f64=1E-10;",
        "const __suffix__:f64=204.24f64;",
        "const f32:f32=1.0f64;const const:f64=-0.;",
        "const _:f32=0.;const Z9_:f64=-0.;const a:f32=123f32;",
        "const a:f64=-123f64;const a:f32=1e1;const a:f64=10.0E+2;",
        "const a:f32=1e-2f64;const a:f64=1.0e2f32;const a:f64=-1e5f64;",
        " \t\r\n// ёж 🦀\nconst A:f32=1.;\u{2003}const B:f64=2e3;// хвост",
    ] {
        let messages = ParserKind::Antlr.analyze(source);
        assert_eq!(messages.len(), 1, "{source:?}");
        assert!(messages[0].kind == Kind::Info);
        assert!(messages[0].text.contains("ANTLR"));
        assert!(messages[0].text.contains("ошибок — 0"));
    }
}

#[test]
fn both_parsers_accept_empty_and_separator_only_documents() {
    for parser in [ParserKind::Fsm, ParserKind::Antlr] {
        for source in [
            "",
            " ",
            " \r\n\t\u{2003}",
            "//",
            "//🦀ё",
            " \t// первый\r\n// второй\n\u{2003}",
        ] {
            let messages = parser.analyze(source);
            assert_eq!(
                messages.len(),
                1,
                "{parser:?}: {source:?}: {:?}",
                messages
                    .iter()
                    .map(|message| &message.text)
                    .collect::<Vec<_>>()
            );
            assert!(messages[0].kind == Kind::Info, "{parser:?}: {source:?}");
            assert!(messages[0].text.starts_with(parser.label()));
            assert!(messages[0].text.contains("ошибок — 0"));
        }
    }
}

#[test]
fn antlr_rejects_invalid_forms_instead_of_accepting_recovered_trees() {
    for source in [
        "const A:f32=1;",
        "const A:f32=1.e2;",
        "const A:f32=1.f32;",
        "const A:f32=+1.;",
        "const A:f32=.1;",
        "const A:f32=1_000.0;",
        "const A:f16=1.;",
        "const Я:f32=1.;",
        "const  A:f32=1.;",
        "const\tA:f32=1.;",
        "const A:f32=1. ;",
        "const A:f32=// комментарий\n1.;",
        "const A:f32=1.🦀2;",
        "const A:f32=1.; trailing",
        "/* block */const A:f32=1.;",
    ] {
        assert!(!errors(source).is_empty(), "Accepted: {source:?}");
    }
}

#[test]
fn antlr_accepts_leading_spaces_and_names_from_the_gui_examples() {
    for source in [
        "  const f3:f32=-1f32;",
        "const f32:f32=-1f32;",
        "const const:f32=-1f32;",
    ] {
        assert!(errors(source).is_empty(), "{source}");
    }
}

#[test]
fn antlr_explains_incomplete_numbers_without_opaque_token_names() {
    for (number, expected) in [
        ("-", "цифры"),
        ("1e", "цифры"),
        ("1e+", "цифры"),
        ("1.", "';'"),
        ("1.0f32", "';'"),
    ] {
        let source = format!("const A:f32={number}");
        let messages = errors(&source);
        assert!(
            messages.iter().any(|message| {
                message.text.contains("Ожидалось")
                    && message.text.contains(expected)
                    && message.text.contains("конец ввода")
                    && message.col == Some(source.chars().count() + 1)
                    && message.len == 0
            }),
            "{source}: {:?}",
            messages
                .iter()
                .map(|message| &message.text)
                .collect::<Vec<_>>()
        );
        assert!(
            messages
                .iter()
                .all(|message| !message.text.contains("REAL_LITERAL"))
        );
    }
}

#[test]
fn antlr_reports_the_actual_number_part_and_escapes_control_characters() {
    let messages = errors("const A:f32=1e+;");
    assert_eq!(messages.len(), 1);
    assert_error(&messages[0], (1, 16, 1), "цифры");
    assert_eq!(
        messages[0].text,
        "ANTLR: Ожидалось: цифры (0–9). Получено: «;»."
    );

    let messages = errors("const A:f32=1e");
    assert!(messages[0].text.contains("'+'"));
    assert!(messages[0].text.contains("'-'"));

    let messages = errors("const\tA:f32=1.;");
    assert!(messages[0].text.contains("Получено: «\\t»"));
    assert!(!messages[0].text.contains('\t'));
}

#[test]
fn antlr_diagnostics_describe_expected_elements_in_russian() {
    for (source, expected) in [
        ("const :f32=1.;", "имя константы"),
        ("const A:f32=;", "цифры"),
        ("const A:f16=1.;", "'f32', 'f64'"),
        ("const A=f32=1.;", "':'"),
        ("const\tA:f32=1.;", "один пробел"),
    ] {
        let messages = errors(source);
        assert!(
            messages
                .iter()
                .any(|message| message.text.contains(expected)),
            "{source:?}: expected {expected}, got {:?}",
            messages
                .iter()
                .map(|message| &message.text)
                .collect::<Vec<_>>()
        );
        assert!(
            messages
                .iter()
                .all(|message| message.text.chars().count() < 200)
        );
    }
}

#[test]
fn antlr_accepts_keyword_names_and_long_tokens() {
    for name in [
        "const", "f32", "f64", "e", "E", "f", "f32e10", "constA", "aconst", "af32b", "name", "f16",
        "_",
    ] {
        let source = format!("const {name}:f32=1.0f64;");
        assert!(errors(&source).is_empty(), "{source}");
    }
    let source = format!(
        "const a{}:f64=1.{};",
        "z".repeat(10_000),
        "2".repeat(10_000)
    );
    assert!(errors(&source).is_empty());
}

#[test]
fn antlr_preserves_whitespace_and_comment_boundaries() {
    for source in [
        "co// comment\nnst A:f32=1.;",
        "const // comment\nA:f32=1.;",
        "const A// comment\n:f32=1.;",
        "const A:f// comment\n32=1.;",
        "const A:f32=1.// comment\n2;",
        "const A:f32=1.0f3// comment\n2;",
        "constA:f32=1.;",
        "const\nA:f32=1.;",
        "const A :f32=1.;",
        "const A: f32=1.;",
        "const A:f 32=1.;",
        "const A:f32 =1.;",
        "const A:f32= 1.;",
        "const A:f32=1.\n;",
        "const A:f32=1.0f 32;",
    ] {
        assert!(!errors(source).is_empty(), "Accepted: {source:?}");
    }
}

#[test]
fn antlr_errors_use_one_based_character_positions_and_unicode_lengths() {
    let source = "// ёж 🦀\r\nconst A:f32=🦀1.;";
    let messages = errors(source);
    let error = &messages[0];
    assert_eq!((error.line, error.col, error.len), (Some(2), Some(13), 1));
    assert!(error.text.contains("🦀"));
}

#[test]
fn antlr_rejects_every_incomplete_prefix() {
    let source = "const A:f32=-1.25E-10f64;";
    for end in 1..source.len() {
        let prefix = &source[..end];
        assert!(!errors(prefix).is_empty(), "Accepted: {prefix:?}");
    }
}

#[test]
fn antlr_reports_zero_length_eof_at_token_boundaries() {
    for source in [
        "const",
        "const ",
        "const A",
        "const A:",
        "const A:f32",
        "const A:f32=",
        "const A:f32=-",
        "const A:f32=-1.25E-10f64",
        "// ёж 🦀\r\nconst A:f32=1.",
    ] {
        let messages = errors(source);
        let lines: Vec<_> = source.split('\n').collect();
        let column = lines.last().unwrap().chars().count() + 1;
        assert!(
            messages.iter().any(|message| {
                message.line == Some(lines.len()) && message.col == Some(column) && message.len == 0
            }),
            "Missing EOF diagnostic: {source:?}"
        );
    }
}

#[test]
fn antlr_highlights_whole_tokens_in_character_coordinates() {
    let messages = errors("// ёж 🦀\r\nconst A:wrong=1.;");
    assert_error(&messages[0], (2, 9, 5), "wrong");
    assert!(messages[0].text.contains("'f32', 'f64'"));
}

#[test]
fn antlr_and_fsm_agree_on_number_forms_and_single_character_mutations() {
    let accepts = |parser: ParserKind, source: &str| {
        parser
            .analyze(source)
            .iter()
            .all(|message| message.kind != Kind::Error)
    };
    for number in [
        "0.",
        "-0.",
        "123f32",
        "1.0f64",
        "1e2",
        "1E+2f32",
        "-1.25e-10f64",
        "1",
        ".1",
        "+1.",
        "1.e2",
        "1.f32",
        "1e",
        "1e+",
        "1_000.0",
        "NaN",
    ] {
        let source = format!("const E_f32z9:f64={number};");
        assert_eq!(
            accepts(ParserKind::Antlr, &source),
            accepts(ParserKind::Fsm, &source),
            "{source}"
        );
    }
    let source = "const E_f32z9:f64=-1.25E-10f32;";
    for index in 0..source.len() {
        for replacement in ["", " ", "@", "🦀", ";", "e", "2"] {
            let mutated = format!("{}{replacement}{}", &source[..index], &source[index + 1..]);
            assert_eq!(
                accepts(ParserKind::Antlr, &mutated),
                accepts(ParserKind::Fsm, &mutated),
                "{mutated:?}"
            );
        }
    }
}

#[test]
fn antlr_and_fsm_agree_on_composed_number_forms() {
    for sign in ["", "-", "+"] {
        for mantissa in ["0", "001", "12.", "0.0", "01.002", ".1", "1..0"] {
            for exponent in ["", "e0", "E+02", "e-3", "e", "e+", "e--1"] {
                for suffix in ["", "f32", "f64", "f16", "F32"] {
                    let source = format!("const A:f64={sign}{mantissa}{exponent}{suffix};");
                    assert_eq!(
                        errors(&source).is_empty(),
                        ParserKind::Fsm
                            .analyze(&source)
                            .iter()
                            .all(|message| message.kind != Kind::Error),
                        "{source}"
                    );
                }
            }
        }
    }
}

#[test]
fn selecting_fsm_preserves_its_existing_recovery() {
    assert_eq!(ParserKind::default(), ParserKind::Fsm);
    let source = "const A:f32=1.@@2;";
    let messages = ParserKind::Fsm.analyze(source);
    assert!(messages[0].text.contains("@@"));
    assert_eq!(messages[0].len, 2);
    assert!(
        messages
            .last()
            .unwrap()
            .text
            .contains("после нейтрализации — 1")
    );
    assert!(
        errors(source)
            .iter()
            .all(|message| message.text.starts_with("ANTLR:"))
    );
}
