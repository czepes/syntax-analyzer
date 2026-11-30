use super::truncate_left;
use unicode_segmentation::UnicodeSegmentation;

#[test]
fn left_truncation_respects_width_and_grapheme_boundaries() {
    for (text, width, expected) in [
        ("", 0.0, ""),
        ("short.rs", 8.0, "short.rs"),
        ("short.rs", 9.0, "short.rs"),
        ("/path/file.rs", 8.0, "…file.rs"),
        ("/path/file.rs", 4.0, "….rs"),
        ("/path/file.rs", 1.0, "…"),
        ("/path/file.rs", 0.0, ""),
        ("/путь/я.rs", 5.0, "…я.rs"),
        ("/path/e\u{301}.rs", 5.0, "…e\u{301}.rs"),
        ("/path/👩‍💻.rs", 5.0, "…👩‍💻.rs"),
        ("/path/का.rs", 5.0, "…का.rs"),
    ] {
        let measure = |value: &str| value.graphemes(true).count() as f32;
        let actual = truncate_left(text, width, measure);
        assert_eq!(actual, expected, "Width {width}: {text}");
        assert!(measure(&actual) <= width);
    }
    for text in ["/path/का.rs", "/path/👩‍💻.rs"] {
        let actual = truncate_left(text, 5.0, |value| value.chars().count() as f32);
        assert_eq!(actual, "….rs");
    }
}
