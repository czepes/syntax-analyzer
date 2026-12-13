use antlr4_runtime::{SyntaxErrorEvent, TOKEN_EOF, Token, Vocabulary};

pub(super) fn format(event: &SyntaxErrorEvent<'_>, vocabulary: &Vocabulary) -> String {
    let Some(token) = event.offending else {
        return event.message.to_owned();
    };
    let received = if token.token_type() == TOKEN_EOF {
        "конец ввода".to_owned()
    } else {
        format!("«{}»", token.text_or_empty().escape_debug())
    };
    format_message(event.message, &received, vocabulary)
}

fn format_message(message: &str, received: &str, vocabulary: &Vocabulary) -> String {
    // Runtime 0.30.0 не передаёт ожидаемый набор отдельно от сообщения.
    let expected = if let Some(rest) = message.strip_prefix("missing ") {
        rest.split_once(" at ").map(|(expected, _)| expected)
    } else if message.starts_with("mismatched input ") || message.starts_with("extraneous input ") {
        message
            .rsplit_once(" expecting ")
            .map(|(_, expected)| expected)
    } else {
        None
    };
    if let Some(expected) = expected {
        return format!(
            "Ожидалось: {}. Получено: {received}.",
            format_expected(expected, vocabulary)
        );
    }
    if message.starts_with("no viable alternative at input ") {
        return format!("Нет допустимого продолжения; получено: {received}.");
    }
    message.to_owned()
}

fn format_expected(expected: &str, vocabulary: &Vocabulary) -> String {
    expected
        .strip_prefix('{')
        .and_then(|set| set.strip_suffix('}'))
        .unwrap_or(expected)
        .split(", ")
        .map(|name| token_description(name, vocabulary))
        .collect::<Vec<_>>()
        .join(", ")
}

fn token_description(name: &str, vocabulary: &Vocabulary) -> String {
    let Some(token_type) = vocabulary.token_type(name) else {
        return name.to_owned();
    };
    let description = match vocabulary.symbolic_name(token_type) {
        Some("IDENTIFIER") => "имя константы",
        Some("DIGITS") => "цифры (0–9)",
        Some("EXP") => "'e' или 'E'",
        Some("SPACE") => "один пробел",
        Some("WHITESPACE") => "пробельный разделитель",
        Some("LINE_COMMENT") => "однострочный комментарий",
        Some("EOF") => "конец ввода",
        _ => return vocabulary.display_name(token_type),
    };
    description.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyzer::antlr::generated::real_const_parser;

    #[test]
    fn translates_all_standard_expected_token_messages() {
        let vocabulary = &real_const_parser::metadata().vocabulary();
        for message in [
            "missing DIGITS at '<EOF>'",
            "mismatched input '<EOF>' expecting DIGITS",
            "extraneous input 'wrong' expecting DIGITS",
        ] {
            assert_eq!(
                format_message(message, "конец ввода", vocabulary),
                "Ожидалось: цифры (0–9). Получено: конец ввода."
            );
        }
    }

    #[test]
    fn translates_sets_using_generated_vocabulary() {
        let vocabulary = &real_const_parser::metadata().vocabulary();
        assert_eq!(
            format_expected("{DIGITS, ';', EOF}", vocabulary),
            "цифры (0–9), ';', конец ввода"
        );
        assert_eq!(format_expected("' '", vocabulary), "один пробел");
    }

    #[test]
    fn message_markers_inside_received_text_do_not_change_the_expectation() {
        let vocabulary = &real_const_parser::metadata().vocabulary();
        for message in [
            "missing DIGITS at '// look at this'",
            "mismatched input '// expecting wrong' expecting DIGITS",
        ] {
            assert_eq!(
                format_message(message, "«комментарий»", vocabulary),
                "Ожидалось: цифры (0–9). Получено: «комментарий»."
            );
        }
    }

    #[test]
    fn preserves_unknown_diagnostic_formats() {
        let vocabulary = &real_const_parser::metadata().vocabulary();
        let message = "unrecognized runtime diagnostic";
        assert_eq!(format_message(message, "«x»", vocabulary), message);
        assert_eq!(format_expected("FUTURE_TOKEN", vocabulary), "FUTURE_TOKEN");
    }

    #[test]
    fn formats_no_viable_alternative_without_guessing_expected_tokens() {
        let vocabulary = &real_const_parser::metadata().vocabulary();
        assert_eq!(
            format_message("no viable alternative at input 'x'", "«x»", vocabulary),
            "Нет допустимого продолжения; получено: «x»."
        );
    }
}
