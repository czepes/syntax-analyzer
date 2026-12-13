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
        (
            "bytes://example-1.png",
            include_bytes!("../../pics/example/example-1.png").as_slice(),
        ),
        (
            "bytes://example-2.png",
            include_bytes!("../../pics/example/example-2.png").as_slice(),
        ),
        (
            "bytes://example-3.png",
            include_bytes!("../../pics/example/example-3.png").as_slice(),
        ),
        (
            "bytes://example-4.png",
            include_bytes!("../../pics/example/example-4.png").as_slice(),
        ),
        (
            "bytes://example-5.png",
            include_bytes!("../../pics/example/example-5.png").as_slice(),
        ),
        (
            "bytes://example-6.png",
            include_bytes!("../../pics/example/example-6.png").as_slice(),
        ),
        (
            "bytes://example-7.png",
            include_bytes!("../../pics/example/example-7.png").as_slice(),
        ),
        (
            "bytes://example-8.png",
            include_bytes!("../../pics/example/example-8.png").as_slice(),
        ),
        (
            "bytes://example-9.png",
            include_bytes!("../../pics/example/example-9.png").as_slice(),
        ),
        (
            "bytes://example-10.png",
            include_bytes!("../../pics/example/example-10.png").as_slice(),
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
        "Открывает постановку задачи, грамматику, классификацию грамматики, метод анализа, тестовые примеры, список литературы и ссылку на исходный код программы.",
    ),
    (
        "Парсер: FSM / ANTLR",
        "Выбирает реализацию для следующего запуска. FSM — конечный автомат с методом Айронса; ANTLR — сгенерированный parser со стандартной диагностикой и восстановлением ANTLR.",
    ),
    (
        "Пуск (F5)",
        "Запускает выбранный анализатор текста. Результаты выводятся в нижнюю область. Щелчок по сообщению об ошибке переносит курсор в позицию ошибки.",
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

    pub(super) fn content(self) -> (&'static str, &'static str) {
        match self {
            Self::Task => (
                "Постановка задачи",
                include_str!("../../assets/text/Task.md"),
            ),
            Self::Grammar => ("Грамматика", include_str!("../../assets/text/Grammar.md")),
            Self::Classification => (
                "Классификация грамматики",
                include_str!("../../assets/text/Classification.md"),
            ),
            Self::Analysis => (
                "Метод анализа",
                include_str!("../../assets/text/Analysis.md"),
            ),
            Self::Example => (
                "Тестовый пример",
                include_str!("../../assets/text/Example.md"),
            ),
            Self::Bibliography => (
                "Список литературы",
                include_str!("../../assets/text/Bibliography.md"),
            ),
            Self::SourceCode => (
                "Исходный код программы",
                include_str!("../../assets/text/SourceCode.md"),
            ),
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
                egui::ScrollArea::vertical().show(ui, |ui| {
                    egui_commonmark::CommonMarkViewer::new().show(ui, &mut self.md_cache, markdown);
                });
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
