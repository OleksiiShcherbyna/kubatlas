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
    all: "All", "Усі", "Все";
    to_do: "To do", "Ще не розв’язані", "Ещё не решённые";
    nothing_here: "Nothing of this kind here.", "Таких тут немає.", "Таких здесь нет.";
    easy: "Easy", "Легке", "Лёгкое";
    medium: "Medium", "Середнє", "Среднее";
    hard: "Hard", "Складне", "Сложное";
    draft: "Draft", "Чернетка", "Черновик";
    show_drafts: "Show drafts", "Показувати чернетки", "Показывать черновики";
    no_tasks: "New tasks for this part are being written.", "Нові завдання для цієї частини ще пишуться.", "Новые задания для этой части ещё пишутся.";
    of_exam: "of the exam", "іспиту", "экзамена";
    back: "Back", "Назад", "Назад";
    task: "Task", "Завдання", "Задание";
    hints: "Hints", "Підказки", "Подсказки";
    solution: "Solution", "Розв’язок", "Решение";
    result: "Result", "Результат", "Результат";
    next_hint: "Show the next hint", "Показати наступну підказку", "Показать следующую подсказку";
    no_hints: "This task has no hints.", "До цього завдання підказок немає.", "К этому заданию подсказок нет.";
    peek: "Try it yourself first: that is how it sticks. The solution stays right here.", "Спершу спробуйте самі, так краще запам’ятовується. Розв’язок чекатиме тут.", "Сначала попробуйте сами, так лучше запоминается. Решение подождёт здесь.";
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
    lab_text: "Kubatlas sets up a small Linux server with Kubernetes on your computer. Break it as much as you like: nothing outside it changes.", "Kubatlas створить на вашому комп’ютері невеликий сервер Linux із Kubernetes. Можете ламати його скільки завгодно: поза ним нічого не зміниться.", "Kubatlas создаст на вашем компьютере небольшой сервер Linux с Kubernetes. Ломайте его сколько угодно: за его пределами ничего не изменится.";
    lab_cost: "It takes 2 processor cores, 3 GB of memory and up to 15 GB of disk space. The first time Ubuntu and Kubernetes are downloaded, about 1 GB.", "Потрібні 2 ядра процесора, 3 ГБ пам’яті й до 15 ГБ на диску. Першого разу завантажаться Ubuntu і Kubernetes, приблизно 1 ГБ.", "Нужны 2 ядра процессора, 3 ГБ памяти и до 15 ГБ на диске. В первый раз скачаются Ubuntu и Kubernetes, примерно 1 ГБ.";
    lab_make: "Create the lab", "Створити лабораторію", "Создать лабораторию";
    lab_start: "Turn the lab on", "Увімкнути лабораторію", "Включить лабораторию";
    lab_stop: "Turn off", "Вимкнути", "Выключить";
    lab_install: "One thing is missing: Multipass, the free program from Canonical that runs the server. Your system will ask for the computer’s password once. After that the lab is created by itself.", "Бракує одного: Multipass, безплатної програми від Canonical, у якій працює сервер. Система один раз запитає пароль комп’ютера, а далі лабораторія створиться сама.", "Не хватает одного: Multipass, бесплатной программы от Canonical, в которой работает сервер. Система один раз спросит пароль компьютера, а дальше лаборатория создастся сама.";
    lab_get: "Install Multipass", "Встановити Multipass", "Установить Multipass";
    lab_look: "Check again", "Перевірити ще раз", "Проверить ещё раз";
    step_machine: "Linux server", "Сервер Linux", "Сервер Linux";
    step_kubernetes: "Kubernetes", "Kubernetes", "Kubernetes";
    step_settling: "The cluster starts", "Кластер запускається", "Кластер запускается";
    shell_ended: "The terminal has been closed.", "Термінал закрито.", "Терминал закрыт.";
    shell_open: "Open it again", "Відкрити знову", "Открыть снова";
    exam: "Practice exam", "Пробний іспит", "Пробный экзамен";
    exam_text: "No hints, no solutions, and the clock is running, just as on the day itself. Tasks are drawn at random by the official weights of the domains.", "Без підказок і розв’язків, а годинник іде, як і в день іспиту. Завдання випадають випадково, за офіційною вагою розділів.", "Без подсказок и решений, а часы идут, как и в день экзамена. Задания выпадают случайно, по официальному весу разделов.";
    exam_short: "There are fewer finished tasks than at the real exam for now, so there is less time too.", "Готових завдань поки менше, ніж на справжньому іспиті, тому й часу менше.", "Готовых заданий пока меньше, чем на настоящем экзамене, поэтому и времени меньше.";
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
    lab_inside: "It takes 2 processor cores, 3 GB of memory and up to 15 GB of disk space. Everything else came with the program: no internet needed.", "Потрібні 2 ядра процесора, 3 ГБ пам’яті й до 15 ГБ на диску. Усе інше вже є в програмі, інтернет не потрібен.", "Нужны 2 ядра процессора, 3 ГБ памяти и до 15 ГБ на диске. Всё остальное уже есть в программе, интернет не нужен.";
    lab_wait: "Finish the installation in the window that has opened. Kubatlas is watching and will go on by itself.", "Завершіть встановлення у вікні, що відкрилося. Kubatlas стежить і продовжить сам.", "Завершите установку в открывшемся окне. Kubatlas следит и продолжит сам.";
    random_task: "Random task", "Випадкове завдання", "Случайное задание";
    random_question: "Random question", "Випадкове питання", "Случайный вопрос";
    keys: "Keys: 1 to 9 pick an answer, Enter confirms", "Клавіші: від 1 до 9 обирають відповідь, Enter підтверджує", "Клавиши: от 1 до 9 выбирают ответ, Enter подтверждает";
    settings: "Settings", "Налаштування", "Настройки";
    look: "Appearance", "Вигляд", "Вид";
    colours: "Colours", "Кольори", "Цвета";
    language: "Language", "Мова", "Язык";
    language_why: "The exam itself is held in English, so read the tasks in English from time to time.", "Сам іспит проходить англійською, тож час від часу читайте завдання англійською.", "Сам экзамен идёт на английском, так что время от времени читайте задания по-английски.";
    size: "Size of everything", "Розмір усього", "Размер всего";
    calm: "Less motion", "Менше руху", "Меньше движения";
    calm_why: "Pages, tabs and bars change at once instead of gliding.", "Сторінки, вкладки й смужки змінюються одразу, без плавних переходів.", "Страницы, вкладки и полосы меняются сразу, без плавных переходов.";
    terminal: "Text in the terminal", "Текст у терміналі", "Текст в терминале";
    drafts_why: "Tasks that are still being rewritten, in English. They never come up in an exam.", "Завдання, які ще переробляються, англійською. На іспиті вони не трапляються.", "Задания, которые ещё переделываются, на английском. На экзамене они не попадаются.";
    forget: "Forget my progress", "Забути мій прогрес", "Забыть мой прогресс";
    forget_why: "Solved tasks and past exams are deleted from this computer.", "Розв’язані завдання й минулі іспити видаляться з цього комп’ютера.", "Решённые задания и прошлые экзамены удалятся с этого компьютера.";
    delete_lab: "Delete the lab", "Видалити лабораторію", "Удалить лабораторию";
    delete_lab_why: "Frees the disk. You can create it again at any time.", "Звільнить диск. Створити її знову можна будь-коли.", "Освободит диск. Создать её снова можно в любой момент.";
    delete: "Delete", "Видалити", "Удалить";
    really: "This cannot be undone.", "Скасувати це не можна.", "Отменить это нельзя.";
    cancel: "Cancel", "Скасувати", "Отмена";
    files_here: "Everything for the lab is on this computer, no internet needed.", "Усе для лабораторії вже на цьому комп’ютері, інтернет не потрібен.", "Всё для лаборатории уже на этом компьютере, интернет не нужен.";
    files_away: "Ubuntu and Kubernetes are downloaded when the lab is created.", "Ubuntu і Kubernetes завантажаться під час створення лабораторії.", "Ubuntu и Kubernetes скачаются при создании лаборатории.";
    version: "Version", "Версія", "Версия";
    look_update: "Check for updates", "Перевірити оновлення", "Проверить обновления";
    looking: "Looking…", "Шукаємо…", "Ищем…";
    latest: "You have the latest version.", "У вас остання версія.", "У вас последняя версия.";
    there_is: "A new version is out:", "Вийшла нова версія:", "Вышла новая версия:";
    get_update: "Update", "Оновити", "Обновить";
    coming: "Downloading the update", "Завантажуємо оновлення", "Скачиваем обновление";
    update_ready: "The update is in place. Restart Kubatlas to use it.", "Оновлення встановлено. Перезапустіть Kubatlas, щоб почати ним користуватися.", "Обновление установлено. Перезапустите Kubatlas, чтобы начать им пользоваться.";
    restart_now: "Restart", "Перезапустити", "Перезапустить";
    auto_update: "Look for updates at the start", "Шукати оновлення під час запуску", "Искать обновления при запуске";
    auto_update_why: "Kubatlas asks GitHub for the number of the latest version and sends nothing about you.", "Kubatlas питає в GitHub номер останньої версії й нічого про вас не надсилає.", "Kubatlas спрашивает у GitHub номер последней версии и ничего о вас не отправляет.";
    from_source: "This copy was built from source, so it is updated with git.", "Цю копію зібрано з вихідного коду, тому оновлюють її через git.", "Эта копия собрана из исходного кода, поэтому обновляют её через git.";
    update_failed: "It did not work:", "Не вийшло:", "Не получилось:";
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
