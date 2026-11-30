use eframe::egui::{self, Align2, RichText};

use super::{APP_TITLE, App};

pub(super) fn install_images(ctx: &egui::Context) {
    for (uri, bytes) in [
        (
            "bytes://grammar-fsm.png",
            include_bytes!("../../pics/grammar/grammar-fsm.drawio.png").as_slice(),
        ),
        (
            "bytes://grammar-fsm-const.png",
            include_bytes!("../../pics/grammar/grammar-fsm-const.drawio.png").as_slice(),
        ),
        (
            "bytes://grammar-fsm-type.png",
            include_bytes!("../../pics/grammar/grammar-fsm-type.drawio.png").as_slice(),
        ),
    ] {
        ctx.include_bytes(uri, bytes);
    }
}

const HELP: &[(&str, &str)] = &[
    (
        "Файл › Создать (Ctrl+N)",
        "Создаёт пустой документ. Если текст изменён, предлагает сохранить изменения.",
    ),
    (
        "Файл › Открыть (Ctrl+O)",
        "Открывает текстовый файл. Файл можно также перетащить в окно программы.",
    ),
    (
        "Файл › Сохранить (Ctrl+S)",
        "Сохраняет документ. Для нового документа запрашивает имя файла.",
    ),
    (
        "Файл › Сохранить как (Ctrl+Shift+S)",
        "Сохраняет документ под новым именем.",
    ),
    (
        "Файл › Выход (Ctrl+Q)",
        "Закрывает программу; при несохранённых изменениях предлагает сохранить их.",
    ),
    (
        "Правка › Отменить / Повторить (Ctrl+Z / Ctrl+Y)",
        "Отмена и повтор изменений текста.",
    ),
    (
        "Правка › Вырезать / Копировать / Вставить",
        "Работа с выделенным фрагментом и буфером обмена (Ctrl+X / Ctrl+C / Ctrl+V).",
    ),
    ("Правка › Удалить", "Удаляет выделенный фрагмент."),
    ("Правка › Выделить все (Ctrl+A)", "Выделяет весь текст."),
    (
        "Текст",
        "Открывает окна с информацией (постановка задачи, грамматика и т. д.). Содержимое будет добавлено позже.",
    ),
    (
        "Пуск (F5)",
        "Запускает анализатор текста. Результаты выводятся в нижнюю область. Щелчок по сообщению об ошибке переносит курсор в позицию ошибки.",
    ),
    ("Справка › Вызов справки (F1)", "Открывает это окно."),
    ("Справка › О программе", "Сведения о программе."),
    (
        "Размер шрифта",
        "Отдельно для редактора и для области результатов: поля в строке состояния. Для редактора также Ctrl + «+» / Ctrl + «−» / Ctrl + 0.",
    ),
    (
        "Границу областей",
        "Можно перетаскивать мышью, меняя соотношение размеров редактора и области результатов.",
    ),
];

#[derive(Clone, Copy, PartialEq)]
pub(super) enum InfoTopic {
    Task,
    Grammar,
    Classification,
    Analysis,
    Example,
    Bibliography,
    SourceCode,
}

impl InfoTopic {
    pub(super) const ALL: [Self; 7] = [
        Self::Task,
        Self::Grammar,
        Self::Classification,
        Self::Analysis,
        Self::Example,
        Self::Bibliography,
        Self::SourceCode,
    ];

    pub(super) fn content(self) -> (&'static str, Option<&'static str>) {
        match self {
            Self::Task => (
                "Постановка задачи",
                Some(include_str!("../../assets/text/Task.md")),
            ),
            Self::Grammar => (
                "Грамматика",
                Some(include_str!("../../assets/text/Grammar.md")),
            ),
            Self::Classification => (
                "Классификация грамматики",
                Some(include_str!("../../assets/text/Classification.md")),
            ),
            Self::Analysis => (
                "Метод анализа",
                Some(include_str!("../../assets/text/Analysis.md")),
            ),
            Self::Example => ("Тестовый пример", None),
            Self::Bibliography => ("Список литературы", None),
            Self::SourceCode => ("Исходный код программы", None),
        }
    }
}

#[derive(Clone, Copy)]
enum SaveChoice {
    Save,
    Discard,
    Cancel,
}

impl App {
    pub(super) fn help_window(&mut self, ctx: &egui::Context) {
        egui::Window::new("Справка — руководство пользователя")
            .open(&mut self.show_help)
            .default_size([520.0, 420.0])
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (heading, description) in HELP {
                        ui.label(RichText::new(*heading).strong());
                        ui.label(*description);
                        ui.add_space(6.0);
                    }
                });
            });
    }

    pub(super) fn about_window(&mut self, ctx: &egui::Context) {
        egui::Window::new("О программе")
            .open(&mut self.show_about)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.heading(APP_TITLE);
                ui.label("Текстовый редактор — оболочка для языкового процессора.");
                ui.label("Версия 0.1");
            });
    }

    pub(super) fn info_window(&mut self, ctx: &egui::Context) {
        let Some(topic) = self.info_window else {
            return;
        };

        let (title, markdown) = topic.content();
        let mut open = true;
        egui::Window::new(title)
            .open(&mut open)
            .default_size([560.0, 460.0])
            .show(ctx, |ui| {
                if let Some(markdown) = markdown {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        egui_commonmark::CommonMarkViewer::new().show(
                            ui,
                            &mut self.md_cache,
                            markdown,
                        );
                    });
                } else {
                    ui.label("Этот раздел будет реализован позже.");
                }
            });
        if !open {
            self.info_window = None;
        }
    }

    pub(super) fn save_prompt(&mut self, ctx: &egui::Context) {
        if self.pending.is_none() {
            return;
        }

        let mut choice = None;
        egui::Window::new("Сохранение изменений")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(format!("Сохранить изменения в «{}»?", self.document.name()));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    for (label, value) in [
                        ("Да", SaveChoice::Save),
                        ("Нет", SaveChoice::Discard),
                        ("Отмена", SaveChoice::Cancel),
                    ] {
                        if ui.button(label).clicked() {
                            choice = Some(value);
                        }
                    }
                });
            });

        let Some(choice) = choice else {
            return;
        };
        let Some(pending) = self.pending.take() else {
            return;
        };
        match choice {
            SaveChoice::Save => {
                if self.save(Some(pending.clone())) {
                    self.execute(ctx, pending);
                }
            }
            SaveChoice::Discard => self.execute(ctx, pending),
            SaveChoice::Cancel => {}
        }
    }
}
