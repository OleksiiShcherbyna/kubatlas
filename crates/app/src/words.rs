//! The words of the window in three languages. A missing one does not compile.

use kubatlas_content::{Language, Level, Matcher};
use kubatlas_grader::Said;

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
    progress: "Progress", "Прогрес", "Прогресс";
    day: "Light", "Світла", "Светлая";
    night: "Dark", "Темна", "Тёмная";
    minutes: "min", "хв", "мин";
    solved: "solved", "розв’язано", "решено";
    easy: "Easy", "Легке", "Лёгкое";
    medium: "Medium", "Середнє", "Среднее";
    hard: "Hard", "Складне", "Сложное";
    draft: "Draft", "Чернетка", "Черновик";
    show_drafts: "Show drafts too: tasks that are still being rewritten", "Показувати й чернетки — завдання, які ще переробляються", "Показывать и черновики — задания, которые ещё перерабатываются";
    no_tasks: "New tasks for this part are being written.", "Нові завдання для цієї частини ще пишуться.", "Новые задания для этой части ещё пишутся.";
    of_exam: "of the exam", "іспиту", "экзамена";
    back: "Back", "Назад", "Назад";
    task: "Task", "Завдання", "Задание";
    hints: "Hints", "Підказки", "Подсказки";
    solution: "Solution", "Розв’язок", "Решение";
    result: "Result", "Результат", "Результат";
    next_hint: "Show the next hint", "Показати наступну підказку", "Показать следующую подсказку";
    no_hints: "This task has no hints.", "До цього завдання підказок немає.", "К этому заданию подсказок нет.";
    peek: "Try it yourself first: that is how it sticks. The solution will still be here when you need it.", "Спершу спробуйте самостійно: так краще запам’ятовується. Розв’язок нікуди не дінеться.", "Сначала попробуйте сами: так лучше запоминается. Решение никуда не денется.";
    show_solution: "Show the solution", "Показати розв’язок", "Показать решение";
    no_solution: "The solution to this task is still being written.", "Розв’язок цього завдання ще пишеться.", "Решение этого задания ещё пишется.";
    docs: "Documentation allowed at the exam", "Документація, дозволена на іспиті", "Документация, разрешённая на экзамене";
    start: "Start the task", "Почати завдання", "Начать задание";
    restart: "Start over", "Почати заново", "Начать заново";
    preparing: "Preparing the cluster…", "Готуємо кластер…", "Готовим кластер…";
    check: "Check", "Перевірити", "Проверить";
    checking: "Checking…", "Перевіряємо…", "Проверяем…";
    not_checked: "Work on the task in the terminal, then press \u{201c}Check\u{201d}.", "Виконайте завдання в терміналі й натисніть «Перевірити».", "Выполните задание в терминале и нажмите «Проверить».";
    all_right: "Everything works", "Усе працює", "Всё работает";
    not_yet: "Not quite there yet", "Ще не все готово", "Ещё не всё готово";
    wanted: "Expected", "Очікувалось", "Ожидалось";
    found: "Found", "Знайдено", "Найдено";
    unknown: "The cluster did not answer. This is not your mistake: try once more.", "Кластер не відповів. Це не ваша помилка: спробуйте ще раз.", "Кластер не ответил. Это не ваша ошибка: попробуйте ещё раз.";
    answer: "Answer", "Відповісти", "Ответить";
    right: "Correct", "Правильно", "Верно";
    wrong: "Incorrect", "Неправильно", "Неверно";
    again: "Try again", "Спробувати ще раз", "Попробовать ещё раз";
    lab: "Lab", "Лабораторія", "Лаборатория";
    lab_on: "running", "працює", "работает";
    lab_off: "off", "вимкнена", "выключена";
    lab_none: "not created yet", "ще не створена", "ещё не создана";
    lab_busy: "starting", "запускається", "запускается";
    lab_missing: "needs Multipass", "потрібен Multipass", "нужен Multipass";
    lab_title: "Your own cluster", "Ваш власний кластер", "Ваш собственный кластер";
    lab_text: "Kubatlas creates a small Linux server with Kubernetes on this computer. It is for practice only and changes nothing else on your computer.", "Kubatlas створить на цьому комп’ютері невеликий сервер Linux із Kubernetes. Він потрібен лише для тренувань і більше нічого на комп’ютері не змінює.", "Kubatlas создаст на этом компьютере небольшой сервер Linux с Kubernetes. Он нужен только для тренировок и больше ничего на компьютере не меняет.";
    lab_cost: "It needs 2 processor cores, 3 GB of memory and up to 15 GB of disk space. Ubuntu and Kubernetes are downloaded the first time, which takes a few minutes.", "Потрібні 2 ядра процесора, 3 ГБ пам’яті й до 15 ГБ на диску. Під час першого запуску завантажаться Ubuntu і Kubernetes: це триває кілька хвилин.", "Нужны 2 ядра процессора, 3 ГБ памяти и до 15 ГБ на диске. При первом запуске скачаются Ubuntu и Kubernetes: это займёт несколько минут.";
    lab_make: "Create the lab", "Створити лабораторію", "Создать лабораторию";
    lab_start: "Turn the lab on", "Увімкнути лабораторію", "Включить лабораторию";
    lab_stop: "Turn off", "Вимкнути", "Выключить";
    lab_install: "The lab runs on Multipass, a free program from Canonical. Install it, then come back here.", "Лабораторія працює на Multipass — безплатній програмі від Canonical. Встановіть її й поверніться сюди.", "Лаборатория работает на Multipass — бесплатной программе от Canonical. Установите её и вернитесь сюда.";
    lab_get: "Download Multipass", "Завантажити Multipass", "Скачать Multipass";
    lab_look: "Check again", "Перевірити ще раз", "Проверить ещё раз";
    step_machine: "Creating the server…", "Створюємо сервер…", "Создаём сервер…";
    step_kubernetes: "Installing Kubernetes…", "Встановлюємо Kubernetes…", "Устанавливаем Kubernetes…";
    step_settling: "Waiting for the cluster to be ready…", "Чекаємо, доки кластер буде готовий…", "Ждём, пока кластер будет готов…";
    shell_ended: "The terminal has been closed.", "Термінал закрито.", "Терминал закрыт.";
    shell_open: "Open it again", "Відкрити знову", "Открыть снова";
    exam: "Practice exam", "Пробний іспит", "Пробный экзамен";
    exam_text: "No hints and no solutions until the end. The clock runs as it does at the real exam, and the tasks follow the official weights of the domains.", "Без підказок і розв’язків до самого кінця. Час іде, як на справжньому іспиті, а завдання добираються за офіційною вагою розділів.", "Без подсказок и решений до самого конца. Время идёт, как на настоящем экзамене, а задания подбираются по официальному весу разделов.";
    exam_short: "So far there are fewer finished tasks than at the real exam, so you get less time as well.", "Готових завдань поки менше, ніж на справжньому іспиті, тому й часу менше.", "Готовых заданий пока меньше, чем на настоящем экзамене, поэтому и времени меньше.";
    exam_none: "There are no finished tasks for this exam yet.", "Для цього іспиту ще немає готових завдань.", "Для этого экзамена ещё нет готовых заданий.";
    exam_lab: "Turn the lab on first.", "Спершу ввімкніть лабораторію.", "Сначала включите лабораторию.";
    exam_start: "Begin", "Почати", "Начать";
    exam_finish: "Finish", "Завершити", "Завершить";
    exam_sure: "Finish the exam now?", "Завершити іспит?", "Завершить экзамен?";
    exam_go_on: "Keep working", "Продовжити", "Продолжить";
    exam_grading: "Checking all tasks…", "Перевіряємо всі завдання…", "Проверяем все задания…";
    passed: "Passed", "Складено", "Сдано";
    failed: "Not passed", "Не складено", "Не сдано";
    needed: "pass mark", "прохідний бал", "проходной балл";
    left: "left", "лишилося", "осталось";
    flag: "Come back to it later", "Повернутися пізніше", "Вернуться позже";
    history: "Practice exams", "Пробні іспити", "Пробные экзамены";
    no_history: "Your practice exams will appear here.", "Тут з’являться ваші пробні іспити.", "Здесь появятся ваши пробные экзамены.";
    tasks_solved: "Tasks solved", "Розв’язано завдань", "Решено заданий";
    open: "Open", "Відкрити", "Открыть";
    close: "Close", "Закрити", "Закрыть";
    based_on: "Based on a task from", "За мотивами завдання з", "По мотивам задания из";
    needs: "This task needs an add-on that the lab does not have yet:", "Для цього завдання потрібне доповнення, якого в лабораторії ще немає:", "Для этого задания нужно дополнение, которого в лаборатории ещё нет:";
    next: "Next question", "Наступне питання", "Следующий вопрос";
    read_more: "Read more", "Докладніше", "Подробнее";
    choose: "Correct answers to find", "Скільки відповідей правильні", "Сколько ответов верны";
    right_answer: "Correct answer", "Правильна відповідь", "Правильный ответ";
    may: "allowed", "дозволено", "разрешено";
    may_not: "forbidden", "заборонено", "запрещено";
    through: "gets through", "з’єднання встановлюється", "соединение устанавливается";
    blocked: "is blocked", "з’єднання заблоковано", "соединение заблокировано";
    all_ready: "all replicas are ready", "усі репліки готові", "все реплики готовы";
    ready_count: "ready replicas", "готових реплік", "готовых реплик";
    an_answer: "an answer", "відповідь", "ответ";
    answer_with: "an answer containing", "відповідь, яка містить", "ответ, в котором есть";
    origin: "a running pod to test from", "запущений под, з якого можна перевірити", "работающий под, из которого можно проверить";
    absent: "this must not exist", "цього не має бути", "этого быть не должно";
    other_than: "anything but", "будь-що, крім", "что угодно, кроме";
    containing: "contains", "містить", "содержит";
    lacking: "does not contain", "не містить", "не содержит";
    not_installed: "is not installed", "не встановлено", "не установлен";
    too_long: "The lab took too long to answer. Try again.", "Лабораторія надто довго не відповідає. Спробуйте ще раз.", "Лаборатория слишком долго не отвечает. Попробуйте ещё раз.";
    not_ours: "There is already a server named kubatlas that this program did not create, so it was left alone.", "Сервер із назвою kubatlas уже існує, але створила його не ця програма, тому вона його не чіпає.", "Сервер с именем kubatlas уже есть, но создан не этой программой, поэтому она его не трогает.";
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

/// Which form of a word goes with a number in Ukrainian and Russian: `1`, `2` to `4`, the rest.
fn form(n: usize) -> usize {
    match (n % 10, n % 100) {
        (_, 11..=14) => 2,
        (1, _) => 0,
        (2..=4, _) => 1,
        _ => 2,
    }
}

/// `1 task`, `2 tasks`; only the word.
pub fn tasks(language: Language, n: usize) -> &'static str {
    match language {
        Language::English if n == 1 => "task",
        Language::English => "tasks",
        Language::Ukrainian => ["завдання", "завдання", "завдань"][form(n)],
        Language::Russian => ["задание", "задания", "заданий"][form(n)],
    }
}

/// `30 minutes`; only the word.
pub fn minutes(language: Language, n: usize) -> &'static str {
    match language {
        Language::English if n == 1 => "minute",
        Language::English => "minutes",
        Language::Ukrainian => ["хвилина", "хвилини", "хвилин"][form(n)],
        Language::Russian => ["минута", "минуты", "минут"][form(n)],
    }
}

/// `4 of 8 points`.
pub fn points(language: Language, earned: u32, total: u32) -> String {
    // After "of" there are only two forms: that for one and that for all others.
    let one = form(total as usize) == 0;
    match language {
        Language::English => {
            let word = if total == 1 { "point" } else { "points" };
            format!("{earned} of {total} {word}")
        }
        Language::Ukrainian => {
            format!("{earned} з {total} {}", if one { "бала" } else { "балів" })
        }
        Language::Russian => {
            format!(
                "{earned} из {total} {}",
                if one { "балла" } else { "баллов" }
            )
        }
    }
}

impl Words {
    /// What a check wanted or found.
    pub fn said(&self, said: &Said) -> String {
        match said {
            Said::Raw(text) => text.clone(),
            Said::Like(matcher) => self.like(matcher),
            Said::Without(what) => format!("{what}: {}", self.absent),
            Said::Ready(count) if count.is_empty() => self.all_ready.into(),
            Said::Ready(count) => format!("{}: {count}", self.ready_count),
            Said::Allowed(yes) => if *yes { self.may } else { self.may_not }.into(),
            Said::Through(yes) => if *yes { self.through } else { self.blocked }.into(),
            Said::Answer(part) if part.is_empty() => self.an_answer.into(),
            Said::Answer(part) => format!("{} {part:?}", self.answer_with),
            Said::Origin => self.origin.into(),
        }
    }

    fn like(&self, matcher: &Matcher) -> String {
        let not = matcher.not.iter().map(|x| (self.other_than, x));
        let has = matcher.contains.iter().map(|x| (self.containing, x));
        let lacks = matcher.lacks.iter().map(|x| (self.lacking, x));
        let equals = matcher.equals.iter().map(|x| format!("{x:?}"));
        let rest = not.chain(has).chain(lacks);
        equals
            .chain(rest.map(|(word, x)| format!("{word} {x:?}")))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// What went wrong with the lab.
    pub fn trouble(&self, error: &kubatlas_lab::Error) -> String {
        use kubatlas_lab::Error;
        match error {
            Error::Missing(program) => format!("{program} {}", self.not_installed),
            Error::Timeout(_) => self.too_long.into(),
            Error::NotOurs => self.not_ours.into(),
            // The words of another program, which has only its own.
            Error::Failed(_) | Error::Io(_) => error.to_string(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_get_the_right_form_of_a_word() {
        let ru = |n| tasks(Language::Russian, n);
        assert_eq!([1, 21, 101].map(ru), ["задание"; 3]);
        assert_eq!([2, 3, 24, 102].map(ru), ["задания"; 4]);
        assert_eq!([0, 5, 11, 12, 14, 20, 111].map(ru), ["заданий"; 7]);
        assert_eq!(points(Language::Ukrainian, 1, 1), "1 з 1 бала");
        assert_eq!(points(Language::Ukrainian, 4, 8), "4 з 8 балів");
        assert_eq!(points(Language::Russian, 0, 21), "0 из 21 балла");
        assert_eq!(points(Language::English, 1, 2), "1 of 2 points");
    }
}
