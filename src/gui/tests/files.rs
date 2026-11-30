use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

use crate::{
    analyzer::Kind,
    gui::{Pending, Purpose},
};

use super::app_with_text;

pub(super) struct TestDirectory(pub(super) PathBuf);

impl TestDirectory {
    pub(super) fn new() -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "language-processor-tests-{}-{}",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn loading_normalizes_windows_line_endings() {
    let directory = TestDirectory::new();
    let path = directory.0.join("input.rs");
    fs::write(&path, "ёж\r\nconst X: f64 = 1.0;\r\n").unwrap();
    let (mut app, context) = app_with_text("previous");
    app.load(&context, path.clone());
    assert_eq!(app.document.text, "ёж\nconst X: f64 = 1.0;\n");
    assert_eq!(app.document.path, Some(path));
    assert!(!app.document.is_modified());
    assert!(app.status.starts_with("Открыт файл: "));
}

#[test]
fn saving_writes_current_text_and_clears_modified_state() {
    let directory = TestDirectory::new();
    let path = directory.0.join("output.rs");
    let (mut app, _context) = app_with_text("original");
    app.document.text = "ёлка\n".into();
    assert!(app.write_to(path.clone()));
    assert_eq!(fs::read_to_string(&path).unwrap(), "ёлка\n");
    assert_eq!(app.document.path, Some(path.clone()));
    assert!(!app.document.is_modified());

    app.document.text = "second edit".into();
    assert!(app.save(None));
    assert_eq!(fs::read_to_string(&path).unwrap(), "second edit");
    assert!(!app.document.is_modified());
}

#[test]
fn failed_file_operations_preserve_the_current_document() {
    let directory = TestDirectory::new();
    let missing_path = directory.0.join("missing").join("file.rs");
    let (mut app, context) = app_with_text("original");
    app.document.text = "unsaved".into();
    app.load(&context, missing_path.clone());
    assert_eq!(app.document.text, "unsaved");
    assert!(app.document.path.is_none());
    assert!(app.document.is_modified());
    assert!(matches!(app.messages[0].kind, Kind::Error));
    assert!(app.messages[0].text.starts_with("Не удалось открыть файл:"));

    assert!(!app.write_to(missing_path));
    assert_eq!(app.document.text, "unsaved");
    assert!(app.document.path.is_none());
    assert!(app.document.is_modified());
    assert!(matches!(app.messages[1].kind, Kind::Error));
    assert!(
        app.messages[1]
            .text
            .starts_with("Не удалось сохранить файл:")
    );
}

#[test]
fn new_document_save_opens_dialog_and_defers_the_requested_action() {
    let (mut app, _context) = app_with_text("unsaved");
    assert!(!app.save(Some(Pending::New)));
    assert!(matches!(app.purpose, Some(Purpose::SaveAs)));
    assert!(matches!(app.after_save, Some(Pending::New)));
    assert_eq!(app.document.text, "unsaved");
}

#[test]
fn picked_file_opens_and_successful_save_resumes_the_pending_action() {
    let directory = TestDirectory::new();
    let path = directory.0.join("document.rs");
    fs::write(&path, "loaded").unwrap();
    let (mut app, context) = app_with_text("");
    app.execute(&context, Pending::Open);
    app.complete_file_dialog(&context, path.clone());
    assert_eq!(app.document.text, "loaded");
    assert!(app.purpose.is_none());

    app.document.text = "saved before new".into();
    app.start_save_as(Some(Pending::New));
    app.complete_file_dialog(&context, path.clone());
    assert_eq!(fs::read_to_string(path).unwrap(), "saved before new");
    assert!(app.document.text.is_empty());
    assert!(app.purpose.is_none());
    assert!(app.after_save.is_none());
}

#[test]
fn failed_save_does_not_resume_the_pending_action() {
    let directory = TestDirectory::new();
    let path = directory.0.join("missing").join("document.rs");
    let (mut app, context) = app_with_text("original");
    app.document.text = "unsaved".into();
    app.start_save_as(Some(Pending::New));
    app.complete_file_dialog(&context, path);
    assert_eq!(app.document.text, "unsaved");
    assert!(app.document.is_modified());
    assert!(
        app.messages
            .last()
            .unwrap()
            .text
            .starts_with("Не удалось сохранить файл:")
    );
}

#[test]
fn open_path_loads_the_document_and_exit_requests_window_close() {
    let directory = TestDirectory::new();
    let path = directory.0.join("document.rs");
    fs::write(&path, "opened").unwrap();
    let (mut app, context) = app_with_text("");
    app.execute(&context, Pending::OpenPath(path));
    assert_eq!(app.document.text, "opened");
    app.execute(&context, Pending::Exit);
    assert!(app.allow_close);
}
