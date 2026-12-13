mod files;
mod ui;
mod diagnostics;

use eframe::egui;

use super::{
    App, Pending,
    actions::{Action, EditAction, FileAction, ViewAction},
};

fn app_with_text(text: &str) -> (App, egui::Context) {
    let mut app = App::new();
    let context = egui::Context::default();
    super::install_resources(&context);
    app.set_document(&context, text.into(), None);
    (app, context)
}

#[test]
fn error_ranges_follow_edits_and_undo_without_reviving_removed_highlights() {
    let (mut app, context) = app_with_text("const A:f32=1.@@2;\nconst B:f64=3.!!4;");
    app.perform(&context, Action::Run);
    app.set_selection(&context, 0, 0);
    app.replace_selection(&context, "// ёж 🦀\n");
    app.document.record_change();
    app.focus_diagnostic(&context, 1);
    assert_eq!(app.selected_text(), "!!");
    app.replace_selection(&context, "");
    app.document.record_change();
    assert!(app.diagnostics.visible().next().is_none());
    app.perform(&context, Action::Edit(EditAction::Undo));
    app.focus_diagnostic(&context, 1);
    assert!(app.selected_text().is_empty());
    assert!(app.diagnostics.visible().next().is_none());
    app.focus_diagnostic(&context, 0);
    assert_eq!(app.selected_text(), "@@");
    app.perform(&context, Action::Edit(EditAction::Redo));
    app.focus_diagnostic(&context, 0);
    assert_eq!(app.selected_text(), "@@");
    app.perform(&context, Action::Edit(EditAction::Delete));
    assert!(app.diagnostics.visible().next().is_none());
    app.perform(&context, Action::Run);
    assert_eq!(app.messages.len(), 1);
    assert!(app.diagnostics.visible().next().is_none());
}

#[test]
fn replacing_unicode_selection_updates_text_and_cursor() {
    let (mut app, context) = app_with_text("ёжик 🦀");
    app.set_selection(&context, 1, 4);
    assert_eq!(app.selected_text(), "жик");

    app.replace_selection(&context, "лка");
    assert_eq!(app.document.text, "ёлка 🦀");
    assert_eq!(app.selection(), (4, 4));
    assert!(app.document.is_modified());
}

#[test]
fn undo_redo_restore_text_and_changed_position() {
    let (mut app, context) = app_with_text("λabc");
    app.set_selection(&context, 1, 4);
    app.replace_selection(&context, "xyz");
    app.document.record_change();

    app.perform(&context, Action::Edit(EditAction::Undo));
    assert_eq!(app.document.text, "λabc");
    assert_eq!(app.selection(), (1, 1));
    assert!(!app.document.is_modified());

    app.perform(&context, Action::Edit(EditAction::Redo));
    assert_eq!(app.document.text, "λxyz");
    assert_eq!(app.selection(), (1, 1));
    assert!(app.document.is_modified());
}

#[test]
fn new_edit_discards_redo_history() {
    let (mut app, context) = app_with_text("old");
    app.document.text = "first".into();
    app.document.record_change();
    app.perform(&context, Action::Edit(EditAction::Undo));
    app.document.text = "second".into();
    app.document.record_change();
    app.perform(&context, Action::Edit(EditAction::Redo));
    assert_eq!(app.document.text, "second");
}

#[test]
fn unchanged_frames_do_not_create_history_entries() {
    let (mut app, context) = app_with_text("old");
    app.document.text = "new".into();
    app.document.record_change();
    app.document.record_change();
    app.perform(&context, Action::Edit(EditAction::Undo));
    assert_eq!(app.document.text, "old");
    app.perform(&context, Action::Edit(EditAction::Undo));
    assert_eq!(app.document.text, "old");
}

#[test]
fn opening_document_resets_history_results_and_selection() {
    let (mut app, context) = app_with_text("old");
    app.document.text = "edited".into();
    app.document.record_change();
    app.perform(&context, Action::Run);
    app.set_document(&context, "new".into(), Some("example.rs".into()));
    app.perform(&context, Action::Edit(EditAction::Undo));
    app.perform(&context, Action::Edit(EditAction::Redo));
    assert_eq!(app.document.text, "new");
    assert_eq!(app.document.name(), "example.rs");
    assert!(app.messages.is_empty());
    assert!(app.diagnostics.visible().next().is_none());
    assert_eq!(app.selection(), (0, 0));
    assert!(!app.document.is_modified());
}

#[test]
fn dirty_document_requires_confirmation_before_new() {
    let (mut app, context) = app_with_text("original");
    app.document.text = "unsaved".into();
    app.perform(&context, Action::File(FileAction::New));
    assert_eq!(app.document.text, "unsaved");
    assert!(matches!(app.pending, Some(Pending::New)));
}

#[test]
fn clean_document_is_replaced_without_confirmation() {
    let (mut app, context) = app_with_text("original");
    app.perform(&context, Action::File(FileAction::New));
    assert!(app.document.text.is_empty());
    assert!(app.pending.is_none());
    assert!(!app.document.is_modified());
}

#[test]
fn diagnostic_navigation_clamps_column_and_length() {
    let (app, context) = app_with_text("first\nёжик");
    app.jump_to(&context, 2, 2, 2);
    assert_eq!(app.selected_text(), "жи");
    app.jump_to(&context, 2, 99, 99);
    assert_eq!(app.selection(), (10, 10));
}

#[test]
fn history_keeps_last_500_edits() {
    let (mut app, context) = app_with_text("0");
    for value in 1..=501 {
        app.document.text = value.to_string();
        app.document.record_change();
    }
    for _ in 0..501 {
        app.perform(&context, Action::Edit(EditAction::Undo));
    }
    assert_eq!(app.document.text, "1");
}

#[test]
fn font_actions_obey_bounds_and_reset() {
    let (mut app, context) = app_with_text("");
    for _ in 0..100 {
        app.perform(&context, Action::View(ViewAction::FontPlus));
    }
    assert_eq!(app.editor_font, super::EDITOR_FONT_MAX);
    for _ in 0..100 {
        app.perform(&context, Action::View(ViewAction::FontMinus));
    }
    assert_eq!(app.editor_font, super::EDITOR_FONT_MIN);
    app.perform(&context, Action::View(ViewAction::FontReset));
    assert_eq!(app.editor_font, super::EDITOR_FONT_DEFAULT);
}

#[test]
fn selection_edit_actions_handle_empty_and_full_selections() {
    let (mut app, context) = app_with_text("ёжик");
    app.clipboard = None;
    for action in [EditAction::Copy, EditAction::Cut, EditAction::Paste] {
        app.perform(&context, Action::Edit(action));
        assert_eq!(app.document.text, "ёжик");
    }
    app.perform(&context, Action::Edit(EditAction::SelectAll));
    assert_eq!(app.selected_text(), "ёжик");
    app.perform(&context, Action::Edit(EditAction::Delete));
    assert!(app.document.text.is_empty());
}
