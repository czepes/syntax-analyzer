use eframe::egui::{self, Event, Key, Modifiers};

use super::app_with_text;
use crate::gui::{
    APP_TITLE, App, Pending, Purpose,
    actions::{Action, ViewAction},
    windows::InfoTopic,
};

fn frame(app: &mut App, context: &egui::Context, events: Vec<Event>) -> egui::FullOutput {
    frame_at_size(app, context, events, egui::vec2(980.0, 720.0))
}

fn frame_at_size(
    app: &mut App,
    context: &egui::Context,
    events: Vec<Event>,
    size: egui::Vec2,
) -> egui::FullOutput {
    let mut output = context.run_ui(
        egui::RawInput {
            events,
            max_texture_side: Some(4096),
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            ..Default::default()
        },
        |ui| app.show(ui),
    );
    output.textures_delta.clear();
    output
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn painted_text(output: &egui::FullOutput) -> String {
    fn append_text(shape: &egui::Shape, text: &mut String) {
        match shape {
            egui::Shape::Text(shape) => {
                text.push_str(shape.galley.text());
                text.push('\n');
            }
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    append_text(shape, text);
                }
            }
            _ => {}
        }
    }

    let mut text = String::new();
    for shape in &output.shapes {
        append_text(&shape.shape, &mut text);
    }
    text
}

fn click_text(app: &mut App, context: &egui::Context, label: &str) -> egui::FullOutput {
    click_text_at_size(app, context, label, egui::vec2(980.0, 720.0))
}

fn click_text_at_size(
    app: &mut App,
    context: &egui::Context,
    label: &str,
    size: egui::Vec2,
) -> egui::FullOutput {
    let _ = frame_at_size(app, context, vec![], size);
    let output = frame_at_size(app, context, vec![], size);
    let position = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == label => {
                Some(text.pos + text.galley.rect.center().to_vec2())
            }
            _ => None,
        })
        .unwrap_or_else(|| {
            panic!(
                "No visible widget with label {label}: {}",
                painted_text(&output)
            )
        });
    let button_event = |pressed| Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let _ = frame_at_size(
        app,
        context,
        vec![Event::PointerMoved(position), button_event(true)],
        size,
    );
    frame_at_size(app, context, vec![button_event(false)], size)
}

fn status_text_rects(output: &egui::FullOutput) -> Vec<(String, egui::Rect)> {
    output
        .shapes
        .iter()
        .filter_map(|shape| {
            let egui::Shape::Text(text) = &shape.shape else {
                return None;
            };
            let label = text.galley.text();
            let is_status = [
                "Строка:",
                "Файл:",
                "Сохранено:",
                "Открыт файл:",
                "Готово",
                "Новый документ",
                "Размер шрифта",
                "редактор:",
                "вывод:",
            ]
            .iter()
            .any(|prefix| label.starts_with(prefix))
                || label.ends_with(" pt")
                || label.parse::<f32>().is_ok()
                || label.starts_with('/')
                || label.starts_with('…');
            is_status.then(|| {
                let rect = text.galley.rect.translate(text.pos.to_vec2());
                assert!(
                    shape.clip_rect.contains_rect(rect),
                    "Clipped status label: {label}: {rect:?} by {:?}",
                    shape.clip_rect
                );
                (label.to_owned(), rect)
            })
        })
        .collect()
}

fn assert_status_fits(output: &egui::FullOutput, size: egui::Vec2, single_row: bool) {
    let texts = status_text_rects(output);
    for prefix in ["Строка:", "редактор:", "вывод:"] {
        assert!(texts.iter().any(|(text, _)| text.starts_with(prefix)));
    }
    assert_eq!(
        texts
            .iter()
            .filter(|(text, _)| text.ends_with(" pt"))
            .count(),
        2
    );
    let rect_for = |prefix: &str| {
        texts
            .iter()
            .find(|(text, _)| text.starts_with(prefix))
            .unwrap_or_else(|| panic!("Missing status label: {prefix}"))
            .1
    };
    let position = rect_for("Строка:");
    let path = texts
        .iter()
        .find(|(text, _)| {
            text.starts_with('/') || text.starts_with('…') || text == "Новый документ"
        })
        .expect("Missing document path")
        .1;
    let fonts = rect_for("Размер шрифта");
    let status = texts
        .iter()
        .find(|(text, _)| {
            ["Готово", "Сохранено:", "Открыт файл:"]
                .iter()
                .any(|prefix| text.starts_with(prefix))
        })
        .expect("Missing action status")
        .1;
    assert!(
        (position.center().y - status.center().y).abs() < 1.0,
        "Position {position:?}, status {status:?}, size {size:?}"
    );
    assert!((path.center().y - fonts.center().y).abs() < 1.0);
    let separators: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::LineSegment { points, stroke }
                if stroke.width > 0.0 && stroke.color != egui::Color32::TRANSPARENT =>
            {
                Some((points, shape.clip_rect))
            }
            _ => None,
        })
        .collect();
    if single_row {
        assert!((position.center().y - path.center().y).abs() < 1.0);
        assert!(position.right() < path.left());
        assert!(path.right() < status.left());
        assert!(status.right() < fonts.left());
        assert!(
            separators.iter().any(|(points, clip)| {
                points[0].x == points[1].x
                    && points[0].x > path.right()
                    && points[0].x < status.left()
                    && points[0].y <= path.top()
                    && points[1].y >= path.bottom()
                    && points.iter().all(|point| clip.contains(*point))
            }),
            "Missing vertical separator between document and status at {size:?}"
        );
    } else {
        assert!(position.bottom() < path.top());
        assert!((position.left() - path.left()).abs() < 1.0);
        assert!(
            separators.iter().any(|(points, clip)| {
                points[0].y == points[1].y
                    && points[0].y > position.bottom()
                    && points[0].y < path.top()
                    && points[0].x <= position.left()
                    && points[1].x >= fonts.right()
                    && points.iter().all(|point| clip.contains(*point))
            }),
            "Missing horizontal separator between status rows at {size:?}"
        );
    }
    assert!(position.left() < 10.0);
    assert!(position.right() < status.left());
    assert!(path.right() < fonts.left());
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
    for (index, (text, rect)) in texts.iter().enumerate() {
        assert!(
            screen.contains_rect(*rect),
            "Outside window: {text}: {rect:?}"
        );
        for (other, other_rect) in &texts[index + 1..] {
            assert!(
                !rect.intersect(*other_rect).is_positive(),
                "Overlapping: {text} {rect:?} and {other} {other_rect:?}"
            );
        }
    }
}

#[test]
fn saved_and_opened_file_status_fits_without_overlapping_at_supported_sizes() {
    let directory = super::files::TestDirectory::new();
    let nested = directory.0.join("длинный-каталог-".repeat(8));
    std::fs::create_dir(&nested).unwrap();
    let path = nested.join("вещественные-константы.rs");
    for size in [
        egui::vec2(680.0, 420.0),
        egui::vec2(909.0, 626.0),
        egui::vec2(980.0, 720.0),
        egui::vec2(1440.0, 900.0),
    ] {
        let (mut app, context) = app_with_text("const A:f32=1.;\nconst B:f64=2.;");
        app.document.path = Some(path.clone());
        app.set_selection(&context, 19, 19);
        let _ = frame_at_size(
            &mut app,
            &context,
            vec![key(Key::S, Modifiers::COMMAND)],
            size,
        );
        assert!(app.status.starts_with("Сохранено:"));
        for _ in 0..2 {
            let output = frame_at_size(&mut app, &context, vec![], size);
            assert!(painted_text(&output).contains("Сохранено:"));
            assert!(
                painted_text(&output).contains("Строка: 2, столбец: 4"),
                "{}",
                painted_text(&output)
            );
            assert_status_fits(&output, size, size.x >= 916.0);
        }
        app.load(&context, path.clone());
        let output = frame_at_size(&mut app, &context, vec![], size);
        assert!(painted_text(&output).contains("Открыт файл:"));
        assert_status_fits(&output, size, size.x >= 916.0);
    }
}

#[test]
fn new_document_status_and_font_controls_fit_after_window_resize() {
    let (mut app, context) = app_with_text("");
    for width in [1440.0, 680.0, 1200.0, 980.0, 1920.0, 909.0] {
        let size = egui::vec2(width, 420.0);
        let output = frame_at_size(&mut app, &context, vec![], size);
        assert!(
            painted_text(&output).contains("Новый документ"),
            "Width {width}: {}",
            painted_text(&output)
        );
        assert!(painted_text(&output).contains("Готово"));
        assert_status_fits(&output, size, size.x >= 916.0);
    }
}

#[test]
fn status_switches_rows_at_the_available_width_boundary() {
    let (mut app, context) = app_with_text("");
    let margins = egui::Frame::side_top_panel(&context.global_style())
        .total_margin()
        .sum();
    for (available, single_row) in [(899.0, false), (900.0, true), (899.0, false)] {
        let size = egui::vec2(available + margins.x, 420.0);
        let output = frame_at_size(&mut app, &context, vec![], size);
        assert_status_fits(&output, size, single_row);
    }
}

#[test]
fn two_row_status_panel_reserves_space_for_the_separator_and_both_row_gaps() {
    let (mut app, context) = app_with_text("");
    let size = egui::vec2(680.0, 420.0);
    for padding in [2.0, 10.0] {
        context.global_style_mut(|style| style.spacing.button_padding.y = padding);
        let mut minimum_height = 0.0;
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                ..Default::default()
            },
            |ui| {
                let row = ui.spacing().interact_size.y.max(
                    ui.text_style_height(&egui::TextStyle::Button)
                        + 2.0 * ui.spacing().button_padding.y,
                );
                let margins = egui::Frame::side_top_panel(ui.style()).total_margin().sum();
                minimum_height = 2.0 * row + margins.y;
                minimum_height += ui.spacing().item_spacing.y * 2.0 + 1.0;
                app.status_bar(ui);
            },
        );
        output.textures_delta.clear();
        let panel_height = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect) if rect.rect.width() == size.x => Some(rect.rect.height()),
                _ => None,
            })
            .expect("Missing status panel background");
        assert!(
            (panel_height - minimum_height).abs() <= 1.0,
            "Expected two rows and separator spacing: {minimum_height}, got {panel_height}"
        );
    }
}

#[test]
fn status_font_buttons_keep_their_padding_inside_the_panel() {
    let (mut app, context) = app_with_text("");
    context.global_style_mut(|style| style.spacing.button_padding.y = 10.0);
    for width in [680.0, 1440.0, 680.0] {
        let size = egui::vec2(width, 720.0);
        let output = frame_at_size(&mut app, &context, vec![], size);
        assert_status_fits(&output, size, width > 1200.0);
        for (_, text_rect) in status_text_rects(&output)
            .into_iter()
            .filter(|(text, _)| text.ends_with(" pt"))
        {
            let button = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Rect(rect)
                        if rect.rect.contains(text_rect.center()) && rect.rect.width() < 100.0 =>
                    {
                        Some((rect.rect, shape.clip_rect))
                    }
                    _ => None,
                })
                .expect("Missing font button background");
            assert!(button.1.contains_rect(button.0), "Clipped font button");
        }
    }
}

#[test]
fn truncated_status_and_path_show_the_full_text_on_hover() {
    for (width, document) in [
        (680.0, false),
        (680.0, true),
        (1440.0, false),
        (1440.0, true),
    ] {
        let size = egui::vec2(width, 720.0);
        let (mut app, context) = app_with_text("");
        let path = format!("/{}константы.rs", "очень-длинный-каталог/".repeat(20));
        app.document.path = Some(path.clone().into());
        app.status = format!("Сохранено: {path}");
        context.global_style_mut(|style| {
            style.interaction.tooltip_delay = 0.0;
            style.interaction.show_tooltips_only_when_still = false;
        });
        let _ = frame_at_size(&mut app, &context, vec![], size);
        let output = frame_at_size(&mut app, &context, vec![], size);
        let full_text = if document {
            path.clone()
        } else {
            app.status.clone()
        };
        let text = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text)
                    if if document {
                        text.galley.text().starts_with('/') || text.galley.text().starts_with('…')
                    } else {
                        text.galley.text().starts_with("Сохранено:")
                    } =>
                {
                    Some(text)
                }
                _ => None,
            })
            .unwrap();
        let visible: String = text.galley.rows[0]
            .glyphs
            .iter()
            .map(|glyph| glyph.chr)
            .collect();
        assert_ne!(visible, full_text);
        let position = text.pos + text.galley.rect.center().to_vec2();
        let _ = frame_at_size(
            &mut app,
            &context,
            vec![Event::PointerMoved(position)],
            size,
        );
        let output = frame_at_size(&mut app, &context, vec![], size);
        assert!(
            output.shapes.iter().any(|shape| {
                matches!(&shape.shape, egui::Shape::Text(text)
                if text.galley.text() == full_text && !text.galley.elided)
            }),
            "Full tooltip missing: {full_text}"
        );
    }
}

#[test]
fn document_path_truncates_on_the_left_and_keeps_the_filename_visible() {
    let filename = "константы.rs";
    for path in [
        filename.to_owned(),
        format!("/tmp/{filename}"),
        format!("/{}{filename}", "длинный-каталог/".repeat(20)),
    ] {
        for width in [680.0, 980.0, 1440.0] {
            let (mut app, context) = app_with_text("");
            app.document.path = Some(path.clone().into());
            let size = egui::vec2(width, 720.0);
            let output = frame_at_size(&mut app, &context, vec![], size);
            let (text, clip_rect) = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.text().ends_with(filename) => {
                        Some((text, shape.clip_rect))
                    }
                    _ => None,
                })
                .expect("Missing document path");
            let visible: String = text.galley.rows[0]
                .glyphs
                .iter()
                .map(|glyph| glyph.chr)
                .collect();
            assert!(visible.ends_with(filename), "Width {width}: {visible}");
            if path.len() > 100 {
                assert!(
                    visible.starts_with('…'),
                    "Expected left truncation: {visible}"
                );
                assert!(path.ends_with(visible.trim_start_matches('…')));
            } else {
                assert_eq!(visible, path);
            }
            assert!(clip_rect.contains_rect(text.galley.rect.translate(text.pos.to_vec2())));
        }
    }
}

#[test]
fn status_font_controls_edit_the_correct_font_and_keep_their_limits() {
    for width in [680.0, 1440.0] {
        let (mut app, context) = app_with_text("");
        let size = egui::vec2(width, 720.0);
        for (label, value, editor, output) in [
            ("30", "99", 60.0, 15.0),
            ("15", "99", 60.0, 40.0),
            ("60", "0", 8.0, 40.0),
            ("40", "0", 8.0, 8.0),
        ] {
            let _ = click_text_at_size(&mut app, &context, label, size);
            let _ = frame_at_size(&mut app, &context, vec![Event::Text(value.into())], size);
            let _ = frame_at_size(
                &mut app,
                &context,
                vec![key(Key::Enter, Modifiers::NONE)],
                size,
            );
            assert_eq!(app.editor_font, editor);
            assert_eq!(app.output_font, output);
        }
    }
}

#[test]
fn typing_and_shortcuts_work_through_the_rendered_editor() {
    let (mut app, context) = app_with_text("const X: f32 = 1.0;");
    let _ = frame(&mut app, &context, vec![]);
    let _ = frame(&mut app, &context, vec![Event::Text("// ёж\n".into())]);
    assert_eq!(app.document.text, "// ёж\nconst X: f32 = 1.0;");
    assert!(app.document.is_modified());

    let _ = frame(&mut app, &context, vec![key(Key::Z, Modifiers::COMMAND)]);
    assert_eq!(app.document.text, "const X: f32 = 1.0;");
    let _ = frame(
        &mut app,
        &context,
        vec![key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT)],
    );
    assert_eq!(app.document.text, "// ёж\nconst X: f32 = 1.0;");

    let _ = frame(&mut app, &context, vec![key(Key::F5, Modifiers::NONE)]);
    assert_eq!(app.status, "Анализ выполнен");
    assert!(
        app.messages
            .iter()
            .any(|message| message.kind == crate::analyzer::Kind::Error)
    );
    assert_eq!(app.last_title, format!("{APP_TITLE} — Новый документ *"));

    let output = frame(&mut app, &context, vec![]);
    let text = painted_text(&output);
    assert!(text.contains("Результаты работы"));
    assert!(text.contains("Пропущен недопустимый фрагмент"));
    assert!(text.contains("Анализ выполнен"));
}

#[test]
fn analysis_reports_real_errors_and_clicking_selects_the_invalid_fragment() {
    let source = "// заголовок 🦀\r\nconst A:f32=1.@ё2; // хвост\nconst B:f64=3.;";
    let (mut app, context) = app_with_text(source);
    let _ = frame(&mut app, &context, vec![key(Key::F5, Modifiers::NONE)]);
    assert_eq!(app.messages.len(), 2);
    assert_eq!(app.messages[0].len, 2);
    let output = frame(&mut app, &context, vec![]);
    assert!(painted_text(&output).contains("@ё"));
    let diagnostic = app.messages[0].text.clone();
    let _ = click_text(&mut app, &context, &diagnostic);
    let start = source[..source.find('@').unwrap()].chars().count();
    assert_eq!(app.selection(), (start, start + 2));
    assert_eq!(app.selected_text(), "@ё");
    assert_eq!(app.document.text, source);
    assert!(!app.document.is_modified());
}

#[test]
fn rerunning_analysis_replaces_old_errors_with_a_success_summary() {
    let (mut app, context) = app_with_text("const A:f32=1;");
    let _ = click_text(&mut app, &context, "Пуск");
    assert!(app.messages.len() > 1);
    app.set_document(
        &context,
        "// заголовок\nconst A:f32=1.; // между\nconst B:f64=2e3; // хвост".into(),
        None,
    );
    let _ = frame(&mut app, &context, vec![key(Key::F5, Modifiers::NONE)]);
    assert_eq!(app.messages.len(), 1);
    assert!(app.messages[0].kind == crate::analyzer::Kind::Info);
    let output = frame(&mut app, &context, vec![]);
    assert!(painted_text(&output).contains("без ошибок — 2"));
}

#[test]
fn file_shortcuts_save_open_and_close_the_document() {
    let directory = super::files::TestDirectory::new();
    let path = directory.0.join("document.rs");
    let (mut app, context) = app_with_text("original");
    app.document.path = Some(path.clone());
    app.document.text = "saved edit".into();
    let _ = frame(&mut app, &context, vec![key(Key::S, Modifiers::COMMAND)]);
    assert_eq!(std::fs::read_to_string(path).unwrap(), "saved edit");
    assert!(!app.document.is_modified());

    let _ = frame(&mut app, &context, vec![key(Key::O, Modifiers::COMMAND)]);
    assert!(matches!(app.purpose, Some(Purpose::Open)));
    let output = frame(&mut app, &context, vec![key(Key::Q, Modifiers::COMMAND)]);
    assert!(app.allow_close);
    assert!(
        output.viewport_output[&egui::ViewportId::ROOT]
            .commands
            .iter()
            .any(|command| matches!(command, egui::ViewportCommand::Close))
    );
}

#[test]
fn save_as_shortcut_does_not_trigger_regular_save() {
    let (mut app, context) = app_with_text("unsaved");
    let directory = super::files::TestDirectory::new();
    let path = directory.0.join("should-not-be-written.rs");
    app.document.path = Some(path.clone());
    let _ = frame(
        &mut app,
        &context,
        vec![key(Key::S, Modifiers::COMMAND | Modifiers::SHIFT)],
    );
    assert!(matches!(app.purpose, Some(Purpose::SaveAs)));
    assert!(!path.exists());
}

#[test]
fn help_about_and_information_windows_render_their_content() {
    let (mut app, context) = app_with_text("");
    app.perform(&context, Action::View(ViewAction::About));
    let _ = frame(&mut app, &context, vec![key(Key::F1, Modifiers::NONE)]);
    let _ = frame(&mut app, &context, vec![]);
    let output = frame(&mut app, &context, vec![]);
    let text = painted_text(&output);
    assert!(text.contains("Версия 0.1"));
    assert!(text.contains("Создаёт пустой документ."));

    app.show_help = false;
    app.show_about = false;
    for topic in InfoTopic::ALL {
        app.perform(&context, Action::View(ViewAction::Info(topic)));
        let _ = frame(&mut app, &context, vec![]);
        let output = frame(&mut app, &context, vec![]);
        let text = painted_text(&output);
        let (title, markdown) = topic.content();
        assert!(text.contains(title), "Missing title: {title}");
        if markdown.is_none() {
            assert!(text.contains("Этот раздел будет реализован позже."));
        } else {
            assert!(!text.contains("Этот раздел будет реализован позже."));
        }
    }
}

fn decoded_image(
    app: &mut App,
    context: &egui::Context,
    uri: &str,
) -> std::sync::Arc<egui::ColorImage> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        match context.try_load_image(uri, egui::load::SizeHint::default()) {
            Ok(egui::load::ImagePoll::Ready { image }) => return image,
            Ok(egui::load::ImagePoll::Pending { .. }) => {
                assert!(
                    std::time::Instant::now() < deadline,
                    "Image decoding timed out: {uri}"
                );
                let _ = frame(app, context, vec![]);
            }
            Err(error) => panic!("Image did not decode: {uri}: {error}"),
        }
    }
}

#[test]
fn analysis_images_are_embedded_decoded_and_painted() {
    let (mut app, context) = app_with_text("");
    app.perform(
        &context,
        Action::View(ViewAction::Info(InfoTopic::Analysis)),
    );
    let _ = frame(&mut app, &context, vec![]);
    let markdown = InfoTopic::Analysis.content().1.unwrap();
    let mut textures = Vec::new();
    for name in ["grammar-fsm", "grammar-fsm-const", "grammar-fsm-type"] {
        let uri = format!("bytes://{name}.png");
        assert!(
            markdown.contains(&format!("]({uri})")),
            "Missing image: {uri}"
        );
        let image = decoded_image(&mut app, &context, &uri);
        assert!(image.width() > 0 && image.height() > 0);
        let texture = context
            .try_load_texture(
                &uri,
                egui::TextureOptions::default(),
                egui::load::SizeHint::default(),
            )
            .unwrap();
        let egui::load::TexturePoll::Ready { texture } = texture else {
            panic!("Texture is not ready: {uri}");
        };
        textures.push(texture.id);
    }
    let _ = frame(&mut app, &context, vec![]);
    let output = frame(&mut app, &context, vec![]);
    let pointer = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == "Метод анализа" => {
                Some(text.pos + egui::vec2(100.0, 100.0))
            }
            _ => None,
        })
        .expect("Information window title is missing");
    let _ = frame(
        &mut app,
        &context,
        vec![
            Event::PointerMoved(pointer),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -400.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    let output = frame(&mut app, &context, vec![]);
    assert!(context.tessellate(output.shapes, output.pixels_per_point).iter().any(|primitive| {
        matches!(&primitive.primitive, egui::epaint::Primitive::Mesh(mesh) if textures.contains(&mesh.texture_id))
    }), "No diagram was painted in the information window");
}

#[test]
fn new_shortcut_keeps_unsaved_text_and_displays_confirmation() {
    let (mut app, context) = app_with_text("original");
    app.document.text = "unsaved".into();
    let _ = frame(&mut app, &context, vec![key(Key::N, Modifiers::COMMAND)]);
    let _ = frame(&mut app, &context, vec![]);
    let output = frame(&mut app, &context, vec![]);
    assert_eq!(app.document.text, "unsaved");
    assert!(matches!(app.pending, Some(Pending::New)));
    let text = painted_text(&output);
    assert!(text.contains("Сохранить изменения в «Новый документ»?"));
    assert!(text.contains("Отмена"));
}

#[test]
fn save_prompt_buttons_preserve_or_discard_the_document() {
    let (mut app, context) = app_with_text("original");
    app.document.text = "unsaved".into();
    let _ = click_text(&mut app, &context, "Файл");
    let _ = click_text(&mut app, &context, "Создать");
    assert!(matches!(app.pending, Some(Pending::New)));
    let _ = click_text(&mut app, &context, "Отмена");
    assert_eq!(app.document.text, "unsaved");
    assert!(app.pending.is_none());

    let _ = frame(&mut app, &context, vec![key(Key::N, Modifiers::COMMAND)]);
    let _ = click_text(&mut app, &context, "Нет");
    assert!(app.document.text.is_empty());
    assert!(!app.document.is_modified());
    assert!(app.pending.is_none());
}

#[test]
fn saving_from_confirmation_writes_before_creating_new_document() {
    let directory = super::files::TestDirectory::new();
    let path = directory.0.join("saved.rs");
    let (mut app, context) = app_with_text("original");
    app.document.path = Some(path.clone());
    app.document.text = "unsaved".into();
    let _ = frame(&mut app, &context, vec![key(Key::N, Modifiers::COMMAND)]);
    let _ = click_text(&mut app, &context, "Да");
    assert_eq!(std::fs::read_to_string(path).unwrap(), "unsaved");
    assert!(app.document.text.is_empty());
    assert!(app.pending.is_none());
}

#[test]
fn selection_stays_visible_when_editor_loses_focus() {
    let (mut app, context) = app_with_text("abc\nёж\nlast");
    let _ = frame(&mut app, &context, vec![]);
    app.set_selection(&context, 1, 9);
    let _ = frame(&mut app, &context, vec![]);
    context.memory_mut(|memory| memory.surrender_focus(App::editor_id()));
    let output = frame(&mut app, &context, vec![]);
    assert_eq!(app.selected_text(), "bc\nёж\nla");
    let selection_color = context
        .global_style()
        .visuals
        .selection
        .bg_fill
        .gamma_multiply(0.45);
    let highlights = output
        .shapes
        .iter()
        .filter(
            |shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.fill == selection_color),
        )
        .count();
    assert_eq!(highlights, 3);
}

#[test]
fn copy_and_cut_menu_items_use_the_preserved_selection() {
    let (mut app, context) = app_with_text("ёжик 🦀");
    app.clipboard = None;
    app.set_selection(&context, 0, 4);
    let _ = frame(&mut app, &context, vec![]);
    let _ = click_text(&mut app, &context, "Правка");
    let output = click_text(&mut app, &context, "Копировать");
    assert!(output.platform_output.commands.iter().any(|command| {
        matches!(command, egui::OutputCommand::CopyText(text) if text == "ёжик")
    }));
    assert_eq!(app.document.text, "ёжик 🦀");
    let _ = click_text(&mut app, &context, "Правка");
    let output = click_text(&mut app, &context, "Вырезать");
    assert!(output.platform_output.commands.iter().any(|command| {
        matches!(command, egui::OutputCommand::CopyText(text) if text == "ёжик")
    }));
    assert_eq!(app.document.text, " 🦀");
}
