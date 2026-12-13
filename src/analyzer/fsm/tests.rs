use super::analyze;
use crate::analyzer::{Kind, Message};

fn errors(source: &str) -> Vec<Message> {
    analyze(source)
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
fn plain_messages_have_severity_but_no_source_position() {
    for (message, kind) in [
        (Message::info("summary"), Kind::Info),
        (Message::error_plain("file error"), Kind::Error),
    ] {
        assert!(message.kind == kind);
        assert!(message.line.is_none());
        assert!(message.col.is_none());
        assert_eq!(message.len, 0);
        assert!(!message.text.is_empty());
    }
}

#[test]
fn accepts_report_examples_and_all_number_forms() {
    for source in [
        "const point1:f32=0.001;",
        "const EXPONENT:f64=1E-10;",
        "const __suffix__:f64=204.24f64;",
        "const _:f32=0.;",
        "const Z9_:f64=-0.;",
        "const a:f32=123f32;",
        "const a:f64=-123f64;",
        "const a:f32=1e1;",
        "const a:f64=10.0E+2;",
        "const a:f32=1e-2f64;",
        "const a:f64=1.0e2f32;",
        "const a:f32=1.0f32;",
    ] {
        let messages = analyze(source);
        assert!(errors(source).is_empty(), "Rejected: {source}");
        assert_eq!(messages.len(), 1);
        assert_eq!(
            messages[0].text,
            "FSM: Синтаксический анализ завершён: объявлений без ошибок — 1; после нейтрализации — 0; ошибок — 0."
        );
    }
}

#[test]
fn accepts_multiple_declarations_and_boundary_whitespace() {
    let source = " \t\r\nconst A:f32=1.;const B:f64=2e3;\n\tconst C:f32=4f64;\u{2003}";
    let messages = analyze(source);
    assert!(errors(source).is_empty());
    assert_eq!(messages.len(), 1);
    assert!(messages[0].text.contains("без ошибок — 3"));
}

#[test]
fn accepts_line_comments_at_declaration_boundaries() {
    for (source, declarations) in [
        ("// заголовок 🦀\nconst A:f32=1.;", 1),
        ("const A:f32=1.;// хвост без LF", 1),
        ("const A:f32=1.; // const B:f64=2.;", 1),
        ("const A:f32=1.; // ; @ ??\nconst B:f64=2e3;", 2),
        (
            " \t// первый\r\n// второй\r\nconst A:f32=1.;\r\n// хвост\r\n",
            1,
        ),
        (
            "//\nconst A:f32=1.;\u{2003}// между\n\tconst B:f64=2.; //",
            2,
        ),
    ] {
        let messages = analyze(source);
        assert_eq!(messages.len(), 1, "{source:?}");
        assert!(messages[0].kind == Kind::Info);
        assert_eq!(
            messages[0].text,
            format!(
                "FSM: Синтаксический анализ завершён: объявлений без ошибок — {declarations}; после нейтрализации — 0; ошибок — 0."
            )
        );
    }
}

#[test]
fn comment_only_documents_are_valid() {
    for source in ["//", "//🦀ё", "//\r\n  //🦀\n"] {
        let messages = analyze(source);
        assert_eq!(messages.len(), 1, "{source:?}");
        assert!(messages[0].kind == Kind::Info);
        assert_eq!(
            messages[0].text,
            "FSM: Синтаксический анализ завершён: объявлений без ошибок — 0; после нейтрализации — 0; ошибок — 0."
        );
    }
}

#[test]
fn rejects_comment_markers_inside_declarations_and_non_line_comments() {
    for source in [
        "co// комментарий\nnst A:f32=1.;",
        "const // комментарий\nA:f32=1.;",
        "const A// комментарий\n:f32=1.;",
        "const A:f// комментарий\n32=1.;",
        "const A:f32=// комментарий\n1.;",
        "const A:f32=1.// комментарий\n2;",
        "const A:f32=1.0f3// комментарий\n2;",
        "const A:f32=1.// комментарий до EOF",
        "/",
        "/ /\nconst A:f32=1.;",
        "/* block */const A:f32=1.;",
    ] {
        assert!(!errors(source).is_empty(), "Accepted: {source:?}");
    }
}

#[test]
fn boundary_comments_preserve_positions_and_do_not_change_irons_recovery() {
    for (source, position, fragment) in [
        (
            "//🦀\r\nconst A:f32=1.; // хвост\n// ещё\nconst B:f64=@@2.;",
            (4, 13, 2),
            "@@",
        ),
        ("// заголовок\nconst A:f32=1.", (2, 15, 0), "конец ввода"),
        ("/const A:f32=1.;", (1, 1, 1), "\"/\""),
        ("@//const A:f32=1.;", (1, 1, 3), "@//"),
    ] {
        let messages = errors(source);
        assert_eq!(messages.len(), 1, "{source:?}");
        assert_error(&messages[0], position, fragment);
    }
}

#[test]
fn rejects_extensions_not_in_the_grammar() {
    for source in [
        "const A:f32=1;",
        "const A:f32=1.e2;",
        "const A:f32=1.f32;",
        "const A:f32=+1.;",
        "const A:f32=.1;",
        "const A:f32=1_000.0;",
        "const A:f32=1e;",
        "const A:f32=1e+;",
        "const A:f32=1e-;",
        "const A:f32=1ff32;",
        "const A:f16=1.;",
        "const A:F32=1.;",
        "const 9A:f32=1.;",
        "const Я:f32=1.;",
        "CONST A:f32=1.;",
        "const A:f32=NaN;",
        "const A:f32=inf;",
        "const A:f32=1.0; trailing",
    ] {
        assert!(!errors(source).is_empty(), "Accepted: {source}");
    }
}

#[test]
fn enforces_exact_whitespace_inside_a_declaration() {
    for source in [
        "constA:f32=1.;",
        "const  A:f32=1.;",
        "const\tA:f32=1.;",
        "const\nA:f32=1.;",
        "const A :f32=1.;",
        "const A: f32=1.;",
        "const A:f 32=1.;",
        "const A:f32 =1.;",
        "const A:f32= 1.;",
        "const A:f32=1. ;",
        "const A:f32=1.\n;",
        "const A:f32=1.0f 32;",
    ] {
        assert!(!errors(source).is_empty(), "Accepted: {source}");
    }
}

#[test]
fn irons_reports_one_contiguous_fragment_and_resumes_in_the_same_state() {
    let source = "const A:f32=1.@@🦀2;\nconst B:f64=3.;";
    let messages = analyze(source);
    let errors = errors(source);
    assert_eq!(errors.len(), 1);
    let error = &errors[0];
    assert_error(error, (1, 15, 3), "@@🦀");
    assert!(error.text.contains("цифра"));
    assert!(error.text.contains("';'"));
    let summary = &messages.last().unwrap().text;
    assert!(summary.contains("без ошибок — 1"));
    assert!(summary.contains("после нейтрализации — 1"));
    assert!(summary.contains("ошибок — 1"));
}

#[test]
fn irons_applies_inside_expanded_keyword_and_type_transitions() {
    let source = "co!?nst A:f3xx2=1f6yy4;";
    let errors = errors(source);
    assert_eq!(errors.len(), 3);
    for (error, fragment, expected) in [
        (&errors[0], "!?", "'n'"),
        (&errors[1], "xx", "'2'"),
        (&errors[2], "yy", "'4'"),
    ] {
        assert!(error.text.contains(fragment));
        assert!(error.text.contains(expected));
        assert_eq!(error.len, 2);
    }
}

#[test]
fn irons_preserves_state_and_tracks_character_positions() {
    let cases: &[(&str, &[_])] = &[
        (
            "const A:f32=1;\nconst B:f64=2.;",
            &[((1, 14, 10), ";\\nconst B:"), ((2, 12, 3), "=2.")],
        ),
        (
            "const A:f32=1.;\r\nconst B:f64=🦀ё2.;",
            &[((2, 13, 2), "🦀ё")],
        ),
        (
            "const A:f32=1.\r\n@",
            &[((1, 15, 3), "\\r\\n@"), ((2, 2, 0), "конец ввода")],
        ),
    ];
    for (source, expected) in cases {
        let errors = errors(source);
        assert_eq!(errors.len(), expected.len(), "{source:?}");
        for (error, (position, fragment)) in errors.iter().zip(*expected) {
            assert_error(error, *position, fragment);
        }
    }
}

#[test]
fn reports_eof_for_every_incomplete_prefix() {
    let source = "const A:f32=-1.25E-10f64;";
    for end in 1..source.len() {
        let prefix = &source[..end];
        let errors = errors(prefix);
        assert_eq!(errors.len(), 1, "Prefix: {prefix:?}");
        assert_error(&errors[0], (1, end + 1, 0), "конец ввода");
        assert!(errors[0].text.contains("ожидалось"));
    }
}

#[test]
fn empty_and_whitespace_only_documents_are_valid() {
    for source in ["", " ", " \r\n\t\u{2003}"] {
        let messages = analyze(source);
        assert_eq!(messages.len(), 1, "{source:?}");
        assert!(messages[0].kind == Kind::Info);
        assert_eq!(
            messages[0].text,
            "FSM: Синтаксический анализ завершён: объявлений без ошибок — 0; после нейтрализации — 0; ошибок — 0."
        );
    }
}

#[test]
fn long_repetition_uses_no_recursive_stack() {
    let source = format!(
        "const a{}:f64=1.{};",
        "z".repeat(100_000),
        "2".repeat(100_000)
    );
    let messages = analyze(&source);
    assert_eq!(messages.len(), 1);
    assert!(messages[0].text.contains("без ошибок — 1"));
    assert!(messages[0].kind == Kind::Info);
}
