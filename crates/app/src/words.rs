//! The words of the window in three languages. A missing one does not compile.

use kubatlas_content::{Language, Level};

macro_rules! words {
    ($($name:ident: $en:literal, $uk:literal, $ru:literal;)*) => {
        /// Everything the window says.
        #[derive(Debug)]
        pub struct Words { $(pub $name: &'static str,)* }
        const EN: Words = Words { $($name: $en,)* };
        const UK: Words = Words { $($name: $uk,)* };
        const RU: Words = Words { $($name: $ru,)* };
    };
}

words! {
    practice: "Practice", "Практика", "Практика";
    progress: "Progress", "Поступ", "Прогресс";
    day: "Light", "Світла", "Светлая";
    night: "Dark", "Темна", "Тёмная";
    minutes: "min", "хв", "мин";
    ready: "ready tasks", "готових завдань", "готовых заданий";
    solved: "solved", "розв'язано", "решено";
    easy: "Easy", "Легке", "Лёгкое";
    medium: "Medium", "Середнє", "Среднее";
    hard: "Hard", "Складне", "Сложное";
    draft: "Being rewritten", "Переробляється", "Перерабатывается";
    show_drafts: "Also show tasks that are being rewritten", "Показати й завдання, які ще переробляються", "Показать и задания, которые ещё перерабатываются";
    no_tasks: "New tasks for this part are being written.", "Нові завдання для цієї частини ще пишуться.", "Новые задания для этой части ещё пишутся.";
    of_exam: "of the exam", "іспиту", "экзамена";
    back: "Back", "Назад", "Назад";
    task: "Task", "Завдання", "Задание";
    hints: "Hints", "Підказки", "Подсказки";
    solution: "Solution", "Розв'язок", "Решение";
    result: "Result", "Результат", "Результат";
    next_hint: "Show the next hint", "Показати наступну підказку", "Показать следующую подсказку";
    no_hints: "There are no hints for this one.", "До цього завдання підказок немає.", "К этому заданию подсказок нет.";
    peek: "Try it yourself first: that is how it stays with you. The solution will be here when you need it.", "Спершу спробуйте самі: так краще запам'ятовується. Розв'язок нікуди не дінеться.", "Сначала попробуйте сами: так лучше запоминается. Решение никуда не денется.";
    show_solution: "Show the solution", "Показати розв'язок", "Показать решение";
    no_solution: "The solution to this one is still being written.", "Розв'язок цього завдання ще пишеться.", "Решение этого задания ещё пишется.";
    docs: "Allowed at the exam", "Дозволено на іспиті", "Разрешено на экзамене";
    start: "Start the task", "Почати завдання", "Начать задание";
    restart: "Start over", "Почати спочатку", "Начать заново";
    preparing: "Preparing the cluster…", "Готуємо кластер…", "Готовим кластер…";
    check: "Check", "Перевірити", "Проверить";
    checking: "Checking…", "Перевіряємо…", "Проверяем…";
    not_checked: "Work on the task in the terminal, then press \u{201c}Check\u{201d}.", "Виконайте завдання в терміналі й натисніть «Перевірити».", "Выполните задание в терминале и нажмите «Проверить».";
    all_right: "Everything works", "Усе працює", "Всё работает";
    not_yet: "Not quite yet", "Ще не зовсім", "Ещё не совсем";
    points: "points", "балів", "баллов";
    wanted: "Expected", "Очікувалося", "Ожидалось";
    found: "Found", "Знайдено", "Найдено";
    unknown: "The cluster did not answer. This is not your mistake: try once more.", "Кластер не відповів. Це не ваша помилка: спробуйте ще раз.", "Кластер не ответил. Это не ваша ошибка: попробуйте ещё раз.";
    answer: "Answer", "Відповісти", "Ответить";
    right: "That is right", "Правильно", "Верно";
    wrong: "Not this time", "Цього разу ні", "Не в этот раз";
    again: "Try again", "Спробувати ще раз", "Попробовать ещё раз";
    lab: "Lab", "Лабораторія", "Лаборатория";
    lab_on: "running", "працює", "работает";
    lab_off: "off", "вимкнена", "выключена";
    lab_none: "not made yet", "ще не створена", "ещё не создана";
    lab_busy: "starting", "запускається", "запускается";
    lab_missing: "Multipass needed", "потрібен Multipass", "нужен Multipass";
    lab_title: "Your own cluster", "Ваш власний кластер", "Ваш собственный кластер";
    lab_text: "Kubatlas makes a small Linux server with Kubernetes on this computer. It is used for practice only, and nothing outside it is changed.", "Kubatlas створить на цьому комп'ютері невеликий сервер Linux із Kubernetes. Він лише для тренувань, і поза ним нічого не змінюється.", "Kubatlas создаст на этом компьютере небольшой сервер Linux с Kubernetes. Он только для тренировок, и вне его ничего не меняется.";
    lab_cost: "It takes 2 processor cores, 3 GB of memory and up to 15 GB of disk. The first time, Ubuntu and Kubernetes are downloaded, which takes a few minutes.", "Потрібно 2 ядра процесора, 3 ГБ пам'яті й до 15 ГБ на диску. Першого разу завантажуються Ubuntu і Kubernetes, це кілька хвилин.", "Нужно 2 ядра процессора, 3 ГБ памяти и до 15 ГБ на диске. В первый раз скачиваются Ubuntu и Kubernetes, это несколько минут.";
    lab_make: "Make the lab", "Створити лабораторію", "Создать лабораторию";
    lab_start: "Switch the lab on", "Увімкнути лабораторію", "Включить лабораторию";
    lab_stop: "Switch off", "Вимкнути", "Выключить";
    lab_install: "The lab runs on Multipass, a free program by Canonical. Install it and come back.", "Лабораторія працює на Multipass, безплатній програмі від Canonical. Встановіть її й поверніться.", "Лаборатория работает на Multipass, бесплатной программе от Canonical. Установите её и возвращайтесь.";
    lab_get: "Download Multipass", "Завантажити Multipass", "Скачать Multipass";
    lab_look: "Check again", "Перевірити ще раз", "Проверить ещё раз";
    step_machine: "Making the server…", "Створюємо сервер…", "Создаём сервер…";
    step_kubernetes: "Installing Kubernetes…", "Встановлюємо Kubernetes…", "Устанавливаем Kubernetes…";
    step_settling: "Waiting for the cluster…", "Чекаємо на кластер…", "Ждём кластер…";
    shell_ended: "The terminal was closed.", "Термінал закрито.", "Терминал закрыт.";
    shell_open: "Open it again", "Відкрити знову", "Открыть снова";
    exam: "Practice exam", "Пробний іспит", "Пробный экзамен";
    exam_text: "No hints and no solutions until the end. The clock runs like at the real exam, and the tasks are drawn by the official weights.", "Без підказок і розв'язків до самого кінця. Час іде, як на справжньому іспиті, а завдання добираються за офіційними частками.", "Без подсказок и решений до самого конца. Время идёт, как на настоящем экзамене, а задания подбираются по официальным долям.";
    exam_short: "There are fewer finished tasks than at the real exam so far, and the time is shorter to match.", "Готових завдань поки менше, ніж на справжньому іспиті, тому й часу менше.", "Готовых заданий пока меньше, чем на настоящем экзамене, поэтому и времени меньше.";
    exam_none: "There are no finished tasks for this exam yet.", "Для цього іспиту ще немає готових завдань.", "Для этого экзамена ещё нет готовых заданий.";
    exam_lab: "Switch the lab on first.", "Спершу ввімкніть лабораторію.", "Сначала включите лабораторию.";
    exam_start: "Begin", "Почати", "Начать";
    exam_finish: "Finish", "Завершити", "Завершить";
    exam_sure: "Finish the exam now?", "Завершити іспит зараз?", "Завершить экзамен сейчас?";
    exam_go_on: "Go on", "Продовжити", "Продолжить";
    exam_grading: "Checking all tasks…", "Перевіряємо всі завдання…", "Проверяем все задания…";
    passed: "Passed", "Складено", "Сдано";
    failed: "Not passed", "Не складено", "Не сдано";
    needed: "to pass", "для складання", "для сдачи";
    left: "left", "лишилося", "осталось";
    flag: "Come back later", "Повернутися пізніше", "Вернуться позже";
    history: "Practice exams", "Пробні іспити", "Пробные экзамены";
    no_history: "Your practice exams will be listed here.", "Тут з'являться ваші пробні іспити.", "Здесь появятся ваши пробные экзамены.";
    tasks_solved: "Tasks solved", "Розв'язано завдань", "Решено заданий";
    open: "Open", "Відкрити", "Открыть";
    close: "Close", "Закрити", "Закрыть";
    based_on: "Based on a task of", "На основі завдання з", "На основе задания из";
    needs: "This task needs an add-on that the lab does not have yet:", "Для цього завдання потрібне доповнення, якого в лабораторії ще немає:", "Для этого задания нужно дополнение, которого в лаборатории ещё нет:";
}

pub fn of(language: Language) -> &'static Words {
    match language {
        Language::English => &EN,
        Language::Ukrainian => &UK,
        Language::Russian => &RU,
    }
}

impl Words {
    pub fn level(&self, level: Level) -> &'static str {
        match level {
            Level::Easy => self.easy,
            Level::Medium => self.medium,
            Level::Hard => self.hard,
        }
    }
}

/// The language of the system, or English.
pub fn system() -> Language {
    let named = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .find(|v| !v.is_empty())
        .unwrap_or_default();
    Language::ALL
        .into_iter()
        .find(|l| named.starts_with(l.code()))
        .unwrap_or(Language::English)
}
