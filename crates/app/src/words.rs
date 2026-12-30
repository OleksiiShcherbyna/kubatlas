//! The words of the window in three languages. A missing one does not compile.

use kubatlas_content::{Language, Level, Matcher};
use kubatlas_grader::Said;
use kubatlas_lab::Part;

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
    practice: "Tasks", "Завдання", "Задания";
    tree_level: "Level", "Рівень", "Уровень";
    tree_levels: "All levels", "Усі рівні", "Все уровни";
    tree_level_next: "Next level", "Наступний рівень", "Следующий уровень";
    tree_words: "Explanation and examples", "Пояснення та приклади", "Объяснение и примеры";
    tree_why: "Why it is so", "Чому саме так", "Почему именно так";
    tree_goal_name: "Goal", "Мета", "Цель";
    tree_mine: "Your tree", "Ваше дерево", "Ваше дерево";
    tree_missing: "ringed: still to be made", "обведено те, що ще треба зробити", "обведено то, что ещё надо сделать";
    tree_begin: "Press the coloured command, or type it.", "Натисніть кольорову команду або надрукуйте її.", "Нажмите цветную команду или напечатайте её.";
    tree_shell: "Terminal", "Термінал", "Терминал";
    tree_hint: "Hint", "Підказка", "Подсказка";
    tree_list_save: "save and begin", "зберегти й почати", "сохранить и начать";
    tree_list_leave: "leave it", "вийти", "выйти";
    tree_hide: "Hide", "Сховати", "Скрыть";
    tree_touch: "Press anything here or carry it: a commit, a sign, HEAD, a file. Or type.", "Натискайте й перетягуйте що завгодно: коміт, табличку, HEAD, файл. Або друкуйте.", "Нажимайте и перетаскивайте что угодно: коммит, табличку, HEAD, файл. Или печатайте.";
    ice_mine: "Your machine", "Ваша машина", "Ваша машина";
    dock_mine: "Your harbor", "Ваша гавань", "Ваша гавань";
    ice_looked: "The answer stands in the terminal. Nothing has changed.", "Відповідь у терміналі. Нічого не змінилося.", "Ответ в терминале. Ничего не изменилось.";
    dock_touch: "Press anything here or carry it: a stack is an image, a box is a container, a pier is a network, a barrel is a volume. Or type.", "Натискайте й перетягуйте що завгодно: стос це образ, скриня це контейнер, причал це мережа, бочка це том. Або друкуйте.", "Нажимайте и перетаскивайте что угодно: стопка это образ, ящик это контейнер, причал это сеть, бочка это том. Или печатайте.";
    ice_touch: "Press anything here or carry it: a floe is a folder, a fish is a file, the penguin is you. Or type.", "Натискайте й перетягуйте що завгодно: крижина це тека, риба це файл, а пінгвін це ви. Або друкуйте.", "Нажимайте и перетаскивайте что угодно: льдина это папка, рыба это файл, а пингвин это вы. Или печатайте.";
    tree_undo: "Undo", "Скасувати", "Отменить";
    tree_again: "From the start", "Спочатку", "Сначала";
    tree_goal: "Show the goal", "Показати мету", "Показать цель";
    tree_done: "Done, exactly so.", "Готово, саме так.", "Готово, именно так.";
    tree_next: "Next step", "Далі", "Дальше";

    progress: "Progress", "Прогрес", "Прогресс";
    days_in_row: "Days in a row", "Днів поспіль", "Дней подряд";
    new_rank: "New rank", "Нове звання", "Новое звание";
    to_next_rank: "To the next rank:", "До нового звання:", "До нового звания:";
    checked: "checked", "перевірено:", "проверено:";
    lessons: "Lessons", "Уроки", "Уроки";
    lesson: "Lesson", "Урок", "Урок";
    lessons_why: "From the first line of code on. Every example is a whole program: type it, change it, see what it prints.", "Від першого рядка коду. Кожен приклад - це ціла програма: наберіть її, змініть і подивіться, що вона друкує.", "С первой строки кода. Каждый пример - это целая программа: наберите её, измените и посмотрите, что она печатает.";
    lessons_kube: "How to find a fault. Each lesson breaks something small, finds the reason and mends it. Type the commands yourself in your cluster.", "Як знайти поломку. Кожен урок щось маленьке ламає, знаходить причину й лагодить. Набирайте команди самі у своєму кластері.", "Как найти поломку. Каждый урок что-то маленькое ломает, находит причину и чинит. Набирайте команды сами в своём кластере.";
    lessons_git: "From the first commit to a release. Each lesson plays in a folder of its own, so nothing can go wrong.", "Від першого коміту до релізу. Кожен урок живе у власній теці, тож зіпсувати нічого не можна.", "От первого коммита до релиза. Каждый урок живёт в своей папке, так что испортить ничего нельзя.";
    lessons_linux: "What lies beneath everything else: processes, disks, services, rights, network, shell. Type the commands yourself, each lesson cleans up after itself.", "Те, на чому стоїть усе інше: процеси, диски, сервіси, права, мережа, оболонка. Набирайте команди самі, кожен урок прибирає за собою.", "То, на чём стоит всё остальное: процессы, диски, сервисы, права, сеть, оболочка. Набирайте команды сами, каждый урок убирает за собой.";
    lessons_docker: "From the first container to work in production. Type every command yourself, change it, see what happens.", "Від першого контейнера до справжньої роботи. Набирайте кожну команду самі, змінюйте її й дивіться, що станеться.", "От первого контейнера до настоящей работы. Набирайте каждую команду сами, меняйте её и смотрите, что будет.";
    lesson_new: "How is this written?", "Як це пишуть?", "Как это пишут?";
    lesson_look: "The syntax this task needs, on another example:", "Синтаксис для цього завдання, на іншому прикладі:", "Синтаксис для этого задания, на другом примере:";
    lesson_prints: "prints", "друкує", "печатает";
    lesson_run: "Put it into the terminal with the file and all, Enter starts it", "Вставити в термінал разом із файлом, Enter запустить", "Вставить в терминал вместе с файлом, Enter запустит";
    lesson_got: "Got it, next", "Зрозуміло, далі", "Понятно, дальше";
    lesson_last: "Got it", "Зрозуміло", "Понятно";
    lesson_to_task: "Got it, to the task", "Зрозуміло, до завдання", "Понятно, к заданию";
    lesson_try: "Try it yourself", "Спробуйте самі", "Попробуйте сами";
    lesson_answer: "Show the answer", "Показати відповідь", "Показать ответ";
    lesson_hide: "Hide the answer", "Сховати відповідь", "Скрыть ответ";
    lesson_now: "Practical tasks for this lesson", "Практичні завдання до уроку", "Практические задания к уроку";
    videos: "Videos", "Відео", "Видео";
    videos_why: "Free lessons on YouTube, picked by hand. They play right here, large or in a corner beside your task. Watch a part, then try the same here with your own hands.", "Безкоштовні уроки на YouTube, відібрані вручну. Ідуть просто тут: великі або в кутку, поруч із завданням. Подивіться частину, а потім спробуйте те саме тут власноруч.", "Бесплатные уроки на YouTube, отобранные вручную. Идут прямо здесь: крупно или в углу, рядом с заданием. Посмотрите часть, а потом попробуйте то же самое здесь своими руками.";
    hands_on: "Practice", "Практика", "Практика";
    questions: "Questions", "Питання", "Вопросы";
    weak_short: "Weakest topic: no.", "Слабка тема: №", "Слабая тема: №";
    day_open: "The day is open", "День не обрано", "День не выбран";
    new_seal: "New award", "Нова нагорода", "Новая награда";
    at_the_top: "The highest rank there is.", "Вище звання немає.", "Выше звания нет.";
    readiness: "Ready", "Готовність", "Готовность";
    readiness_why: "What is solved, with each topic counting as much as in the exam. The last whole exam or final test makes up half.", "Розв’язані завдання з урахуванням ваги кожної теми. Половину дає останній пробний іспит або підсумкова перевірка.", "Решённые задания с учётом веса каждой темы. Половину даёт последний пробный экзамен или итоговая проверка.";
    most_to_gain: "Weakest topic", "Слабка тема", "Слабая тема";
    all_topics_done: "Every topic is done", "Усі теми пройдено", "Все темы пройдены";
    train: "Train", "Тренувати", "Тренировать";
    training: "Training", "Тренування", "Тренировка";
    plan_today: "Today", "Сьогодні", "Сегодня";
    leg_why: "Your weakest topics, one task after another.", "Найслабші теми, завдання за завданням.", "Самые слабые темы, задание за заданием.";
    leg_done: "All done. Well done!", "Усе зроблено. Чудова робота!", "Всё сделано. Отличная работа!";
    today: "Today", "Сьогодні", "Сегодня";
    today_done: "Done for today", "На сьогодні все", "На сегодня всё";
    for_today: "Begin", "Почати", "Начать";
    left_over: "to go", "лишилося", "осталось";
    when_exam: "When is your exam?", "Коли іспит?", "Когда экзамен?";
    when_exam_why: "Get a plan for every day.", "Отримаєте план на кожен день.", "Получите план на каждый день.";
    pick_day: "Pick the day", "Обрати день", "Выбрать день";
    no_day: "No day", "Без дати", "Без даты";
    day_later: "Can be done later as well.", "Можна й пізніше.", "Можно и позже.";
    exam_today: "The exam is today", "Іспит сьогодні", "Экзамен сегодня";
    exam_today_why: "Read slowly, check twice. Good luck!", "Читайте не поспішаючи, перевіряйте двічі. Успіху!", "Читайте не спеша, проверяйте дважды. Удачи!";
    time_for_exam: "Time for a practice exam", "Час для пробного іспиту", "Самое время для пробного экзамена";
    drill: "Commands", "Команди", "Команды";
    drill_title: "Commands from memory", "Команди з пам’яті", "Команды по памяти";
    drill_why: "At the exam and at work speed comes from the fingers. Read what is to be done, type the command and press Enter: you see at once what was missing. Nothing is run and no cluster is needed.", "На іспиті й у роботі швидкість дають пальці. Прочитайте, що треба зробити, наберіть команду й натисніть Enter: одразу видно, чого бракувало. Нічого не виконується, кластер не потрібен.", "На экзамене и в работе скорость дают пальцы. Прочитайте, что нужно сделать, наберите команду и нажмите Enter: сразу видно, чего не хватило. Ничего не выполняется, кластер не нужен.";
    drill_round_of: "Ten against the clock", "Десять на час", "Десять на время";
    drill_calm: "no clock", "без годинника", "без часов";
    drill_right: "Right,", "Правильно,", "Верно,";
    drill_keys: "Keyboard", "Клавіатура", "Клавиатура";
    drill_book: "All answers", "Усі відповіді", "Все ответы";
    drill_topic: "Train only this topic. Press again for all.", "Тренувати лише цю тему. Натисніть ще раз, щоб повернути всі.", "Тренировать только эту тему. Нажмите ещё раз, чтобы вернуть все.";
    drill_train: "Train this command", "Потренувати цю команду", "Потренировать эту команду";
    drill_new: "new", "нова", "новая";
    drill_once: "right once", "раз правильно", "один раз верно";
    drill_sits: "it sticks", "засвоєно", "освоена";
    drill_known: "known", "засвоєно", "освоено";
    drill_best: "best round", "найкращий раунд", "лучший раунд";
    drill_stop: "Stop", "Зупинити", "Остановить";
    drill_check: "Check", "Перевірити", "Проверить";
    drill_show: "Show me", "Показати", "Показать";
    drill_note: "Return checks.", "Enter перевіряє.", "Enter проверяет.";
    drill_short: "Type k instead of kubectl.", "Замість kubectl досить k.", "Вместо kubectl достаточно k.";
    drill_answer: "This does it", "Правильна команда", "Правильная команда";
    drill_next: "Next command", "Наступна команда", "Следующая команда";
    drill_again: "Once more", "Ще раз", "Ещё раз";
    drill_at_once: "right at once", "з першого разу", "с первого раза";
    drill_time: "time", "час", "время";
    drill_round: "This round", "Цей раунд", "Этот раунд";
    slip_missing: "Missing", "Бракує", "Не хватает";
    slip_extra: "Not needed", "Зайве", "Лишнее";
    seconds: "s", "с", "с";
    welcome: "Welcome aboard", "Вітаємо", "Добро пожаловать";
    welcome_why: "Kubatlas teaches Kubernetes, Docker, Go and what belongs to them: with practice on a real Linux machine inside your computer.", "Kubatlas навчає Kubernetes, Docker, Go і всього, що до них належить: практикою на справжній машині Linux у вашому комп’ютері.", "Kubatlas учит Kubernetes, Docker, Go и всему, что к ним относится: практикой на настоящей машине Linux в вашем компьютере.";
    welcome_exam: "What do you want to learn?", "Що хочете вивчати?", "Что хотите изучать?";
    welcome_way: "How it goes", "Як це працює", "Как это устроено";
    welcome_next: "Next", "Далі", "Дальше";
    welcome_back: "Back", "Назад", "Назад";
    welcome_go: "Let’s go", "Почати", "Начать";
    by_hand: "Practice in a terminal", "Практика в терміналі", "Практика в терминале";
    by_lessons: "Lessons, practice, questions", "Уроки, практика, питання", "Уроки, практика, вопросы";
    by_doing: "Practice, questions", "Практика, питання", "Практика, вопросы";
    way_lesson: "Short lessons from the first line on. Each shows whole code and what it prints.", "Короткі уроки від першого рядка. У кожному цілий код і те, що він друкує.", "Короткие уроки с первой строки. В каждом целый код и то, что он печатает.";
    way_own: "Write it yourself, in the terminal beside the task. The lesson it needs is in a tab next to it.", "Напишіть самі, у терміналі поруч із завданням. Потрібний урок лежить у сусідній вкладці.", "Напишите сами, в терминале рядом с заданием. Нужный урок лежит в соседней вкладке.";
    by_questions: "Questions with answers", "Питання з відповідями", "Вопросы с ответами";
    way_prepare: "The first time a cluster is created by itself. After that a task is ready within seconds.", "Першого разу кластер створиться сам. Далі завдання готове за лічені секунди.", "В первый раз кластер создастся сам. Дальше задание готово за считаные секунды.";
    way_solve: "Work in the terminal beside the task, as in the exam. There are hints when you are stuck.", "Працюйте в терміналі поруч із завданням, як на іспиті. Якщо застрягли, є підказки.", "Работайте в терминале рядом с заданием, как на экзамене. Если застряли, есть подсказки.";
    way_check: "Kubatlas looks at what you did and says what is right and what is still missing.", "Kubatlas перевірить вашу роботу і скаже, що правильно, а чого ще бракує.", "Kubatlas проверит вашу работу и скажет, что верно, а чего ещё не хватает.";
    way_read: "Read", "Прочитайте", "Прочитайте";
    way_read_why: "A short situation and a question, as in the exam.", "Коротка ситуація й питання, як на іспиті.", "Короткая ситуация и вопрос, как на экзамене.";
    way_answer: "Answer", "Дайте відповідь", "Ответьте";
    way_answer_why: "You see at once what is right, and why.", "Ви одразу побачите, що правильно і чому.", "Вы сразу увидите, что верно и почему.";
    own_time: "your time", "ваш час", "ваше время";
    fold: "Hide", "Сховати", "Скрыть";
    cheer: "Onward", "Далі", "Вперёд";
    map_show: "Show the live map of the cluster", "Показати живу карту кластера", "Показать живую карту кластера";
    map_hide: "Hide the map", "Сховати карту", "Скрыть карту";
    map_looking: "Looking around the cluster…", "Оглядаємо кластер…", "Осматриваем кластер…";
    map_empty: "Nothing is here yet. What you create appears on this map.", "Тут ще нічого немає. Те, що ви створите, з’явиться на цій карті.", "Здесь ещё ничего нет. То, что вы создадите, появится на этой карте.";
    map_blind: "Kubernetes does not answer. The map comes back as soon as it does.", "Kubernetes не відповідає. Карта повернеться, щойно він відповість.", "Kubernetes не отвечает. Карта вернётся, как только он ответит.";
    way_ends: "Where the way ends", "Де обривається шлях", "Где обрывается путь";
    awards: "Awards, for all courses together", "Нагороди, за всі курси разом", "Награды, за все курсы вместе";
    journal: "Journal", "Журнал", "Журнал";
    up_next: "Next", "Далі", "Дальше";
    widen: "Terminal only", "Лише термінал", "Только терминал";
    narrow: "Show the task again", "Знову показати завдання", "Снова показать задание";
    books: "Documentation", "Документація", "Документация";
    books_why: "Only these pages are allowed at the exam. They open in your browser.", "На іспиті дозволено лише ці сторінки. Вони відкриються у вашому браузері.", "На экзамене разрешены только эти страницы. Они откроются в вашем браузере.";
    exam_host: "Solve it on", "Розв’язуйте на", "Решайте на";
    tools: "Tools and languages", "Інструменти й мови", "Инструменты и языки";
    courses: "All courses", "Усі курси", "Все курсы";
    program: "Program", "Програма", "Программа";
    key_names: "Keys", "Клавіші", "Клавиши";
    key_check: "Start or check", "Почати або перевірити", "Начать или проверить";
    key_hint: "Next hint", "Наступна підказка", "Следующая подсказка";
    key_next: "Next task", "Наступне завдання", "Следующее задание";
    key_wide: "Terminal only, and back", "Лише термінал і назад", "Только терминал и обратно";
    exam_open_book: "The documentation is allowed. Hints and solutions are not.", "Документацію читати можна. Підказок і розв’язків немає.", "Документацию читать можно. Подсказок и решений нет.";
    exam_closed_book: "No documentation, as on the day.", "Без документації, як на справжньому іспиті.", "Без документации, как на настоящем экзамене.";
    day: "Light", "Світла", "Светлая";
    night: "Dark", "Темна", "Тёмная";
    minutes: "min", "хв", "мин";
    all: "All", "Усі", "Все";
    to_do: "To do", "Лишилося", "Осталось";
    go_on: "Continue", "Продовжити", "Продолжить";
    repeat_due: "Time to repeat", "Час повторити", "Пора повторить";
    repeat_why: "What did not work out comes back until it sticks.", "Що не вийшло, повертається, доки не запам’ятається.", "Что не получилось, возвращается, пока не запомнится.";
    repeat: "Repeat", "Повторити", "Повторить";
    repeat_show: "Show", "Показати", "Показать";
    repeat_all: "All tasks", "Усі завдання", "Все задания";
    find: "Search", "Пошук", "Поиск";
    nothing_here: "Nothing of this kind here.", "Таких тут немає.", "Таких здесь нет.";
    easy: "Easy", "Легке", "Лёгкое";
    medium: "Medium", "Середнє", "Среднее";
    hard: "Hard", "Складне", "Сложное";
    task: "Task", "Завдання", "Задание";
    hints: "Hints", "Підказки", "Подсказки";
    solution: "Solution", "Розв’язок", "Решение";
    result: "Result", "Результат", "Результат";
    next_hint: "Show the next hint", "Показати наступну підказку", "Показать следующую подсказку";
    no_hints: "This task has no hints.", "До цього завдання підказок немає.", "К этому заданию подсказок нет.";
    peek: "Try it yourself first: that is how it sticks. The solution stays right here.", "Спершу спробуйте самі, так краще запам’ятовується. Розв’язок чекатиме тут.", "Сначала попробуйте сами, так лучше запоминается. Решение подождёт здесь.";
    show_solution: "Show the solution", "Показати розв’язок", "Показать решение";
    your_way: "Your way", "Ваш шлях", "Ваш путь";
    our_way: "One good way", "Один добрий шлях", "Один хороший путь";
    no_solution: "The solution to this task is still being written.", "Розв’язок цього завдання ще пишеться.", "Решение этого задания ещё пишется.";
    docs: "Documentation allowed at the exam", "Документація, дозволена на іспиті", "Документация, разрешённая на экзамене";
    start: "Start", "Почати", "Начать";
    restart: "Start over", "Почати заново", "Начать заново";
    preparing: "Preparing the task…", "Готуємо завдання…", "Готовим задание…";
    check: "Check", "Перевірити", "Проверить";
    checking: "Checking…", "Перевіряємо…", "Проверяем…";
    not_checked: "Kubatlas knows nothing about your work until you press Check. Then it looks at what you did and shows, point by point, what is right.", "Kubatlas нічого не знає про вашу роботу, доки ви не натиснете «Перевірити». Тоді він гляне на зроблене й покаже по пунктах, що правильно.", "Kubatlas ничего не знает о вашей работе, пока вы не нажмёте «Проверить». Тогда он посмотрит на сделанное и покажет по пунктам, что верно.";
    all_right: "Everything is right", "Усе правильно", "Всё верно";
    not_yet: "Partly done", "Виконано частково", "Выполнено частично";
    wanted: "Expected", "Очікувалось", "Ожидалось";
    found: "Found", "Знайдено", "Найдено";
    unknown: "The cluster did not answer. This is not your mistake: try once more.", "Кластер не відповів. Це не ваша помилка: спробуйте ще раз.", "Кластер не ответил. Это не ваша ошибка: попробуйте ещё раз.";
    answer: "Answer", "Відповісти", "Ответить";
    right: "Correct", "Правильно", "Верно";
    wrong: "Incorrect", "Неправильно", "Неверно";
    again: "Try again", "Спробувати ще раз", "Попробовать ещё раз";
    lab: "Cluster", "Кластер", "Кластер";
    lab_on: "on", "працює", "работает";
    lab_off: "off", "вимкнено", "выключен";
    lab_none: "not created yet", "ще не створено", "ещё не создан";
    lab_busy: "starting", "запускається", "запускается";
    lab_missing: "needs Multipass", "потрібен Multipass", "нужен Multipass";
    lab_text: "Kubatlas runs a small Linux server with Kubernetes on your computer. Break it as much as you like: nothing outside it changes.", "Kubatlas тримає на вашому комп’ютері невеликий сервер Linux із Kubernetes. Ламайте його скільки завгодно: поза ним нічого не зміниться.", "Kubatlas держит на вашем компьютере небольшой сервер Linux с Kubernetes. Ломайте его сколько угодно: за его пределами ничего не изменится.";
    lab_cost: "It takes 3 GB of memory and up to 15 GB of disk space. The first time Ubuntu and Kubernetes are downloaded, about 1 GB.", "Потрібно 3 ГБ пам’яті й до 15 ГБ на диску. Першого разу завантажаться Ubuntu і Kubernetes, приблизно 1 ГБ.", "Нужно 3 ГБ памяти и до 15 ГБ на диске. В первый раз скачаются Ubuntu и Kubernetes, примерно 1 ГБ.";
    lab_make: "Create the cluster", "Створити кластер", "Создать кластер";
    lab_start: "Turn on", "Увімкнути", "Включить";
    lab_stop: "Turn off", "Вимкнути", "Выключить";
    lab_install: "One thing is missing: Multipass, the free program from Canonical that runs the server. Kubatlas downloads its installer and opens it. Your system will ask for the computer’s password once, and after that everything goes on by itself.", "Бракує одного: Multipass, безплатної програми від Canonical, у якій працює сервер. Kubatlas завантажить і відкриє її встановлення. Система один раз запитає пароль комп’ютера, а далі все піде само.", "Не хватает одного: Multipass, бесплатной программы от Canonical, в которой работает сервер. Kubatlas скачает и откроет её установку. Система один раз спросит пароль компьютера, а дальше всё пойдёт само.";
    lab_get: "Install Multipass", "Встановити Multipass", "Установить Multipass";
    lab_look: "Check again", "Перевірити ще раз", "Проверить ещё раз";
    step_machine: "Linux server", "Сервер Linux", "Сервер Linux";
    step_kubernetes: "Kubernetes", "Kubernetes", "Kubernetes";
    step_settling: "The cluster starts", "Кластер запускається", "Кластер запускается";
    shell_ended: "The terminal has been closed.", "Термінал закрито.", "Терминал закрыт.";
    shell_open: "Open it again", "Відкрити знову", "Открыть снова";
    exam: "Practice exam", "Пробний іспит", "Пробный экзамен";
    changed: "What you have changed", "Що ви змінили", "Что вы изменили";
    changed_why: "The cluster now, compared with how it was at the start. Pods that a Deployment made are left out.", "Кластер зараз порівняно з тим, яким він був на початку. Поди, які створив Deployment, не показано.", "Кластер сейчас по сравнению с тем, каким он был в начале. Поды, которые создал Deployment, не показаны.";
    made: "new", "нове", "новое";
    gone: "removed", "видалено", "удалено";
    altered: "changed", "змінено", "изменено";
    whole_cluster: "the whole cluster", "увесь кластер", "весь кластер";
    exam_again: "Try the mistakes again", "Повторити помилки", "Повторить ошибки";
    exam_again_why: "The same tasks with other names, and less time to match. It does not count as an exam.", "Ті самі завдання з іншими іменами й меншим часом. Іспитом це не вважається.", "Те же задания с другими именами и меньшим временем. Экзаменом это не считается.";
    keep: "Remember the cluster as it is now", "Запам’ятати кластер таким, як зараз", "Запомнить кластер таким, как сейчас";
    back_to_kept: "Return to what was remembered", "Повернутися до запам’ятованого", "Вернуться к запомненному";
    keeping: "Remembering the cluster…", "Запам’ятовую кластер…", "Запоминаю кластер…";
    returning: "Returning to what was remembered…", "Повертаю те, що запам’ятовано…", "Возвращаю то, что запомнено…";
    care: "Check the environment", "Перевірити середовище", "Проверить среду";
    care_why: "Clock, disk, memory, Kubernetes, names. What is wrong is mended at once.", "Годинник, диск, пам’ять, Kubernetes, імена. Що не так, одразу лагодиться.", "Часы, диск, память, Kubernetes, имена. Что не так, сразу чинится.";
    care_look: "Check", "Перевірити", "Проверить";
    care_looking: "Checking…", "Перевіряю…", "Проверяю…";
    care_good: "fine", "добре", "в порядке";
    care_mended: "mended", "полагоджено", "починено";
    care_bad: "needs you", "потрібні ви", "нужны вы";
    memory: "Memory for the cluster, GB", "Пам’ять для кластера, ГБ", "Память для кластера, ГБ";
    memory_why: "3 is enough for all exams. Large tools need 6. Leave at least half for your computer. The cluster starts anew.", "Для всіх іспитів досить 3. Великим інструментам потрібно 6. Лишіть комп’ютеру щонайменше половину. Кластер запуститься заново.", "Для всех экзаменов хватает 3. Большим инструментам нужно 6. Оставьте компьютеру хотя бы половину. Кластер запустится заново.";
    part_clock: "Clock", "Годинник", "Часы";
    part_disk: "Room on the disk", "Місце на диску", "Место на диске";
    part_memory: "Free memory", "Вільна пам’ять", "Свободная память";
    part_names: "Names in the cluster", "Імена в кластері", "Имена в кластере";
    part_image: "The image for the tasks", "Образ для завдань", "Образ для заданий";
    part_internet: "Internet", "Інтернет", "Интернет";
    help_clock: "Switch the cluster off and on again.", "Вимкніть кластер і ввімкніть знову.", "Выключите кластер и включите снова.";
    help_disk: "Delete the cluster below and make a new one. Your progress stays.", "Видаліть кластер нижче й створіть новий. Ваш прогрес лишиться.", "Удалите кластер ниже и создайте новый. Ваш прогресс останется.";
    help_memory: "Start the task over, or give the cluster more memory below.", "Почніть завдання заново або дайте кластеру більше пам’яті нижче.", "Начните задание заново или дайте кластеру больше памяти ниже.";
    help_kubernetes: "Start the task over. If that does not help, delete the cluster below and make a new one.", "Почніть завдання заново. Якщо не допоможе, видаліть кластер нижче й створіть новий.", "Начните задание заново. Если не поможет, удалите кластер ниже и создайте новый.";
    help_image: "Connect to the internet and check again.", "Під’єднайтеся до інтернету й перевірте ще раз.", "Подключитесь к интернету и проверьте ещё раз.";
    help_internet: "The tasks for the exams work without it. Docker, Go and the large tools have to be fetched.", "Завдання для іспитів працюють і без нього. Docker, Go та великі інструменти треба завантажити.", "Задания для экзаменов работают и без него. Docker, Go и большие инструменты нужно скачать.";
    own_tasks: "Own tasks", "Власні завдання", "Свои задания";
    own_open: "Take in a task from a file", "Додати завдання з файлу", "Добавить задание из файла";
    own_open_why: "It appears in the list of its exam, but not in practice exams.", "Воно з’явиться у списку свого іспиту, але не в пробних іспитах.", "Оно появится в списке своего экзамена, но не в пробных экзаменах.";
    own_sample: "A sample to begin with", "Зразок для початку", "Образец для начала";
    own_sample_why: "A small task that works, with notes on every line that matters.", "Невелике робоче завдання з поясненнями до важливих рядків.", "Небольшое рабочее задание с пояснениями к важным строкам.";
    own_trust: "It runs its own commands as administrator in the machine of the cluster, not on your computer. Take it only from people you trust.", "Воно виконує свої команди як адміністратор у машині кластера, не на вашому комп’ютері. Беріть лише від тих, кому довіряєте.", "Оно выполняет свои команды как администратор в машине кластера, не на вашем компьютере. Берите только у тех, кому доверяете.";
    own_take: "Add", "Додати", "Добавить";
    own_go: "Open", "Відкрити", "Открыть";
    own_broken: "This is not a task that works:", "Це завдання не працюватиме:", "Это задание не заработает:";
    house: "Where the cluster runs", "Де працює кластер", "Где работает кластер";
    house_why: "Multipass is a virtual machine: everything works in it. Docker suits those who have it already, but a few tasks about the kernel do not work there. Each has a cluster of its own.", "Multipass це віртуальна машина: у ній працює все. Docker зручний тим, у кого він уже є, але кілька завдань про ядро там не працюють. Кластери в них окремі.", "Multipass это виртуальная машина: в ней работает всё. Docker удобен тем, у кого он уже есть, но несколько заданий про ядро там не работают. Кластеры у них отдельные.";
    needs_machine: "This one works with the kernel itself, and a container shares the kernel of your computer. Choose Multipass in the settings for it.", "Це завдання працює із самим ядром, а контейнер користується ядром вашого комп’ютера. Оберіть для нього Multipass у налаштуваннях.", "Это задание работает с самим ядром, а у контейнера ядро общее с вашим компьютером. Выберите для него Multipass в настройках.";
    docker_missing: "needs Docker", "потрібен Docker", "нужен Docker";
    docker_silent: "Docker does not answer. Start it and look again, or choose Multipass in the settings.", "Docker не відповідає. Запустіть його й перевірте ще раз або оберіть Multipass у налаштуваннях.", "Docker не отвечает. Запустите его и проверьте ещё раз или выберите Multipass в настройках.";
    docker_instead: "Use my Docker instead", "Використати мій Docker", "Использовать мой Docker";
    own_exam: "Final test", "Підсумкова перевірка", "Итоговая проверка";
    own_exam_text: "No hints, no solutions, and the clock is running. The questions are drawn at random from all topics.", "Без підказок і розв’язків, а годинник іде. Питання випадають випадково з усіх тем.", "Без подсказок и решений, а часы идут. Вопросы выпадают случайно из всех тем.";
    station_text: "No hints, no solutions, and the clock is running. You work in the ice, by hand or by typing. Nothing has to be installed.", "Без підказок і розв’язків, а годинник іде. Ви працюєте на льоду, руками або командами. Встановлювати нічого не треба.", "Без подсказок и решений, а часы идут. Вы работаете на льду, руками или командами. Устанавливать ничего не нужно.";
    on_station: "In the ice", "На льоду", "На льду";
    on_machine: "On a real machine", "На справжній машині", "На настоящей машине";
    exam_text: "No hints, no solutions, and the clock is running, just as on the day itself. Tasks are drawn at random by the official weights of the domains.", "Без підказок і розв’язків, а годинник іде, як і в день іспиту. Завдання випадають випадково, за офіційною вагою розділів.", "Без подсказок и решений, а часы идут, как и в день экзамена. Задания выпадают случайно, по официальному весу разделов.";
    good_to_know: "Good to know", "Варто знати", "Полезно знать";
    exam_usual: "As on the day", "Як на іспиті", "Как на экзамене";
    exam_harder: "Harder", "Складніше", "Сложнее";
    exam_harder_text: "Tasks with several things to find out come first, the easy ones hardly at all. The time stays the same: whoever manages this has something to spare on the day.", "Спершу беруться завдання, де треба знайти кілька речей, легких майже немає. Час той самий: хто впорається тут, матиме запас на іспиті.", "Сначала берутся задания, где надо найти несколько вещей, лёгких почти нет. Время то же: кто справится здесь, у того будет запас на экзамене.";
    exam_called: "{n} minutes are left", "Залишилося {n} хвилин", "Осталось {n} минут";
    exam_short: "There are fewer finished tasks than at the real exam for now, so there is less time too.", "Готових завдань поки менше, ніж на справжньому іспиті, тому й часу менше.", "Готовых заданий пока меньше, чем на настоящем экзамене, поэтому и времени меньше.";
    exam_none: "There are no finished tasks for this exam yet.", "Для цього іспиту ще немає готових завдань.", "Для этого экзамена ещё нет готовых заданий.";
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
    film_large: "Larger", "Більше", "Крупнее";
    film_small: "Into the corner", "У куток", "В угол";
    film_outside: "Open on YouTube", "Відкрити на YouTube", "Открыть на YouTube";
    film_from: "on from", "далі з", "дальше с";
    close: "Close", "Закрити", "Закрыть";
    no_extra: "{it} could not be fetched. Is the internet there? Press Start again.", "Не вдалося завантажити {it}. Чи є інтернет? Натисніть «Почати» ще раз.", "Не удалось скачать {it}. Есть ли интернет? Нажмите «Начать» ещё раз.";
    needs_extra: "The first task of this kind fetches {it} into the machine of the cluster. That takes a minute or two and needs the internet, once.", "Перше завдання такого виду завантажує {it} у машину кластера. Це займе хвилину чи дві й потребує інтернету, один раз.", "Первое задание такого вида скачивает {it} в машину кластера. Это займёт минуту или две и потребует интернета, один раз.";
    next: "Next question", "Наступне питання", "Следующий вопрос";
    papers: "Official documentation", "Офіційна документація", "Официальная документация";
    read_more: "Read more", "Докладніше", "Подробнее";
    choose: "Correct answers to find", "Правильних відповідей", "Верных ответов";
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
    no_window: "The window cannot be opened. Update the driver of the graphics card and try again.\n\nThe system says: {why}", "Не вдається відкрити вікно. Оновіть драйвер відеокарти й спробуйте ще раз.\n\nСистема каже: {why}", "Не удаётся открыть окно. Обновите драйвер видеокарты и попробуйте ещё раз.\n\nСистема говорит: {why}";
    damaged: "The file with your progress was damaged, so a new one was begun. The old one is kept here: {file}", "Файл із вашим прогресом пошкоджено, тож розпочато новий. Старий збережено тут: {file}", "Файл с вашим прогрессом повреждён, поэтому начат новый. Старый сохранён здесь: {file}";
    no_virtual: "The computer does not let a virtual machine run. Switch on virtualization in the firmware (BIOS or UEFI: Intel VT-x, AMD SVM), on Windows also “Virtual Machine Platform” or Hyper-V under Windows features, and restart. The questions work without it.", "Комп’ютер не дає запустити віртуальну машину. Увімкніть віртуалізацію в BIOS або UEFI (Intel VT-x, AMD SVM), а у Windows ще й «Платформу віртуальної машини» або Hyper-V у компонентах Windows, і перезавантажте. Питання працюють і без цього.", "Компьютер не даёт запустить виртуальную машину. Включите виртуализацию в BIOS или UEFI (Intel VT-x, AMD SVM), а в Windows ещё и «Платформу виртуальной машины» или Hyper-V в компонентах Windows, и перезагрузите. Вопросы работают и без этого.";
    not_installed: "is not installed", "не встановлено", "не установлен";
    too_long: "The cluster took too long to answer. Try again.", "Кластер надто довго не відповідає. Спробуйте ще раз.", "Кластер слишком долго не отвечает. Попробуйте ещё раз.";
    not_ours: "There is already a server named kubatlas that this program did not create, so it was left alone.", "Сервер із назвою kubatlas уже існує, але створила його не ця програма, тому вона його не чіпає.", "Сервер с именем kubatlas уже есть, но создан не этой программой, поэтому она его не трогает.";
    lab_inside: "It takes 3 GB of memory and up to 15 GB of disk space. Everything else came with the program: no internet needed.", "Потрібно 3 ГБ пам’яті й до 15 ГБ на диску. Усе інше вже є в програмі, інтернет не потрібен.", "Нужно 3 ГБ памяти и до 15 ГБ на диске. Всё остальное уже есть в программе, интернет не нужен.";
    lab_wait: "The installer of Multipass opens in a window of its own. Finish it there. Kubatlas is watching and will go on by itself.", "Встановлення Multipass відкриється в окремому вікні. Завершіть його там. Kubatlas стежить і продовжить сам.", "Установка Multipass откроется в отдельном окне. Завершите её там. Kubatlas следит и продолжит сам.";
    of_the_day: "Task of the day", "Завдання дня", "Задание дня";
    of_the_week: "Incident of the week", "Інцидент тижня", "Инцидент недели";
    random_task: "Random task", "Випадкове завдання", "Случайное задание";
    random_question: "Random question", "Випадкове питання", "Случайный вопрос";
    keys: "Keys: 1 to 9 pick an answer, Enter confirms", "Клавіші: від 1 до 9 обирають відповідь, Enter підтверджує", "Клавиши: от 1 до 9 выбирают ответ, Enter подтверждает";
    settings: "Settings", "Налаштування", "Настройки";
    look: "Appearance", "Вигляд", "Вид";
    colours: "Colours", "Кольори", "Цвета";
    language: "Language", "Мова", "Язык";
    language_why: "The exam itself is held in English, so read the tasks in English from time to time.", "Сам іспит проходить англійською, тож час від часу читайте завдання англійською.", "Сам экзамен идёт на английском, так что время от времени читайте задания по-английски.";
    size: "Scale", "Масштаб", "Масштаб";
    calm: "Less motion", "Менше руху", "Меньше движения";
    calm_why: "Pages, tabs and bars change at once instead of gliding.", "Сторінки, вкладки й смужки змінюються одразу, без плавних переходів.", "Страницы, вкладки и полосы меняются сразу, без плавных переходов.";
    terminal: "Text in the terminal", "Текст у терміналі", "Текст в терминале";
    forget: "Forget my progress", "Забути мій прогрес", "Забыть мой прогресс";
    forget_why: "Solved tasks and past exams are deleted from this computer.", "Розв’язані завдання й минулі іспити видаляться з цього комп’ютера.", "Решённые задания и прошлые экзамены удалятся с этого компьютера.";
    delete_lab: "Delete the cluster", "Видалити кластер", "Удалить кластер";
    delete_lab_why: "Frees the disk. The next task creates a new one.", "Звільнить диск. Наступне завдання створить новий.", "Освободит диск. Следующее задание создаст новый.";
    closing: "When the window is closed", "Коли вікно закривається", "Когда окно закрывается";
    ahead: "Without internet", "Без інтернету", "Без интернета";
    ahead_why: "Some tasks need Docker, Go or OpenTofu, which come with the first of them. Fetch all three now and later these need no internet. About 250 MB.", "Деяким завданням потрібні Docker, Go або OpenTofu, вони завантажуються з першим із них. Завантажте всі три зараз, і далі інтернет для них не знадобиться. Близько 250 МБ.", "Некоторым заданиям нужны Docker, Go или OpenTofu, они скачиваются с первым из них. Скачайте все три сейчас, и дальше интернет для них не понадобится. Около 250 МБ.";
    ahead_off: "The cluster has to be on for this.", "Для цього кластер має працювати.", "Для этого кластер должен работать.";
    ahead_get: "Fetch", "Завантажити", "Скачать";
    ahead_coming: "Fetching", "Завантажується", "Скачивается";
    ahead_there: "All there", "Усе є", "Всё есть";
    closing_why: "A cluster that goes on needs memory, but the next task is ready at once.", "Кластер, що працює, займає пам’ять, зате наступне завдання готове одразу.", "Работающий кластер занимает память, зато следующее задание готово сразу.";
    close_ask: "Ask", "Питати", "Спрашивать";
    close_stop: "Turn off", "Вимикати", "Выключать";
    close_keep: "Leave on", "Не вимикати", "Не выключать";
    leave: "Turn the cluster off too?", "Вимкнути й кластер?", "Выключить и кластер?";
    leave_why: "Left on, it keeps its memory. What you did in it stays in both cases.", "Увімкнений кластер і далі займатиме пам’ять. Зроблене в ньому збережеться в обох випадках.", "Включённый кластер продолжит занимать память. Сделанное в нём сохранится в обоих случаях.";
    leave_exam: "The exam that is on will be lost.", "Розпочатий іспит буде втрачено.", "Начатый экзамен пропадёт.";
    leave_stop: "Turn off and close", "Вимкнути й закрити", "Выключить и закрыть";
    leave_keep: "Leave it on", "Лишити ввімкненим", "Оставить включённым";
    leave_always: "Do this every time", "Завжди робити так", "Всегда делать так";
    leaving: "The cluster is being turned off", "Кластер вимикається", "Кластер выключается";
    leaving_why: "The window closes by itself afterwards.", "Потім вікно закриється саме.", "Потом окно закроется само.";
    leave_now: "Close at once", "Закрити одразу", "Закрыть сразу";
    leave_failed: "The cluster could not be turned off. The window stays open.", "Не вдалося вимкнути кластер. Вікно лишилося відкритим.", "Не удалось выключить кластер. Окно осталось открытым.";
    carry: "Another computer", "Інший комп’ютер", "Другой компьютер";
    carry_out: "Save my progress to a file", "Зберегти прогрес у файл", "Сохранить прогресс в файл";
    carry_out_why: "Solved tasks, exams and ranks, to take along or to keep.", "Розв’язані завдання, іспити та звання: перенести або просто зберегти.", "Решённые задания, экзамены и звания: перенести или просто сохранить.";
    carry_in: "Add progress from a file", "Додати прогрес із файлу", "Добавить прогресс из файла";
    carry_in_why: "It is added to yours. Nothing you have done here is lost.", "Він додасться до вашого. Зроблене тут не загубиться.", "Он добавится к вашему. Сделанное здесь не потеряется.";
    carry_save: "Save…", "Зберегти…", "Сохранить…";
    carry_open: "Open…", "Відкрити…", "Открыть…";
    carry_saved: "Saved.", "Збережено.", "Сохранено.";
    carry_added: "Added to yours.", "Додано до вашого.", "Добавлено к вашему.";
    carry_empty: "There is no progress of Kubatlas in this file.", "У цьому файлі немає прогресу Kubatlas.", "В этом файле нет прогресса Kubatlas.";
    time_by_topic: "Where the time goes", "На що йде час", "На что уходит время";
    time_by_topic_why: "Time spent and time planned in your last exams, for the tasks you opened.", "Витрачений і відведений час у ваших останніх іспитах, лише для відкритих завдань.", "Потраченное и отведённое время в последних экзаменах, только по открытым заданиям.";
    key_list: "Choose a task in the list, open it", "Обрати завдання у списку, відкрити", "Выбрать задание в списке, открыть";
    delete: "Delete", "Видалити", "Удалить";
    really: "This cannot be undone.", "Скасувати це не можна.", "Отменить это нельзя.";
    cancel: "Cancel", "Скасувати", "Отмена";
    files_here: "Everything for the cluster is on this computer, no internet needed.", "Усе для кластера вже на цьому комп’ютері, інтернет не потрібен.", "Всё для кластера уже на этом компьютере, интернет не нужен.";
    files_away: "Ubuntu and Kubernetes are downloaded when the cluster is created.", "Ubuntu і Kubernetes завантажаться під час створення кластера.", "Ubuntu и Kubernetes скачаются при создании кластера.";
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
    lab_leaving: "turning off", "вимикається", "выключается";
    lab_going: "being deleted", "видаляється", "удаляется";
    lab_looking: "one moment", "хвилинку", "минутку";
    lab_why: "It turns on by itself when you start a task or an exam. Turn it off when you are done for today: that frees 3 GB of memory. Your progress stays.", "Він вмикається сам, коли ви починаєте завдання чи іспит. Вимкніть його, коли на сьогодні досить: звільниться 3 ГБ пам’яті. Прогрес залишиться.", "Он включается сам, когда вы начинаете задание или экзамен. Выключите его, когда на сегодня хватит: освободится 3 ГБ памяти. Прогресс останется.";
    not_ready: "The task is not set up yet", "Завдання ще не підготовлене", "Задание ещё не подготовлено";
    not_ready_why: "Press Start. Kubatlas prepares everything the task needs, the terminal opens here, and your time begins.", "Натисніть «Почати». Kubatlas підготує все, що потрібно для завдання, тут відкриється термінал і піде час.", "Нажмите «Начать». Kubatlas подготовит всё, что нужно для задания, здесь откроется терминал и пойдёт время.";
    start_off: "The cluster is turned on first, then your time begins.", "Спершу ввімкнемо кластер, потім піде час.", "Сначала включим кластер, потом пойдёт время.";
    start_none: "The cluster is created first. That takes a few minutes, once.", "Спершу створимо кластер. Це кілька хвилин, і лише один раз.", "Сначала создадим кластер. Это несколько минут, и только один раз.";
    start_missing: "Multipass is installed first, the free program the cluster runs in.", "Спершу встановимо Multipass, безплатну програму, у якій працює кластер.", "Сначала установим Multipass, бесплатную программу, в которой работает кластер.";
    waiting: "The cluster is coming…", "Кластер уже запускається…", "Кластер уже запускается…";
    step_start: "Prepare", "Підготовка", "Подготовка";
    step_solve: "Solve", "Розв’язання", "Решение";
    step_check: "Check", "Перевірка", "Проверка";
    looking_again: "Not all of it is ready yet. Some things need a moment to start, so Kubatlas keeps looking.", "Готово ще не все. Дещо запускається не одразу, тож Kubatlas перевіряє далі.", "Готово ещё не всё. Кое-что запускается не сразу, поэтому Kubatlas проверяет дальше.";
    nothing_yet: "Nothing has been done yet", "Поки нічого не зроблено", "Пока ничего не сделано";
    nothing_yet_why: "Everything is as it was when you started. This check does not count as an attempt.", "Тут усе так само, як на початку. Ця перевірка не вважається спробою.", "Здесь всё так же, как в начале. Эта проверка не считается попыткой.";
    none_right: "Not solved yet", "Ще не розв’язано", "Пока не решено";
    copy: "Copy", "Копіювати", "Копировать";
    copied: "Copied", "Скопійовано", "Скопировано";
    type_in: "Into the terminal", "У термінал", "В терминал";
    topics: "Topics", "Теми", "Темы";
    all_topics: "All topics", "Усі теми", "Все темы";
    next_task: "Next task", "Наступне завдання", "Следующее задание";
    exam_setting: "This task is still being prepared. Take another one meanwhile.", "Це завдання ще готується. Візьміть поки що інше.", "Это задание ещё готовится. Возьмите пока другое.";
    exam_left_out: "This task could not be prepared. It does not count, so nothing is lost.", "Це завдання не вдалося підготувати. Воно не рахується, тож ви нічого не втрачаєте.", "Это задание не удалось подготовить. Оно не считается, так что вы ничего не теряете.";
    exam_broken: "The tasks could not be prepared. Delete the cluster in the settings and begin again: a new one is created by itself.", "Завдання не вдалося підготувати. Видаліть кластер у налаштуваннях і почніть знову: новий створиться сам.", "Задания не удалось подготовить. Удалите кластер в настройках и начните снова: новый создастся сам.";
    exam_preparing: "Preparing the first tasks…", "Готуємо перші завдання…", "Готовим первые задания…";
    exam_task: "Task", "Завдання", "Задание";
    exam_question: "Question", "Питання", "Вопрос";
    exam_ready: "Everything is ready", "Усе готово", "Всё готово";
    exam_ready_why: "The clock is standing still. It starts when you press the button.", "Годинник ще стоїть. Він піде, коли ви натиснете кнопку.", "Часы ещё стоят. Они пойдут, когда вы нажмёте кнопку.";
    exam_clock: "Start the clock", "Запустити годинник", "Запустить часы";
    exam_call_off: "Not now", "Не зараз", "Не сейчас";
    exam_prepared: "Tasks prepared", "Завдань підготовлено", "Заданий подготовлено";
    exam_preparing_why: "Next you decide when the clock starts. The other tasks are prepared meanwhile.", "Далі ви самі вирішите, коли запустити годинник. Решта завдань готується тим часом.", "Дальше вы сами решите, когда запустить часы. Остальные задания готовятся тем временем.";
    weights: "What the points are given for", "За що дають бали", "За что дают баллы";
    by_topic: "By topic", "За темами", "По темам";
    by_task: "By task", "За завданнями", "По заданиям";
    exams_taken: "practice exams", "пробних іспитів", "пробных экзаменов";
    best: "best result", "найкращий результат", "лучший результат";
    untouched: "not worked on", "не виконувалося", "не выполнялось";
    to_settings: "More in the settings", "Більше в налаштуваннях", "Больше в настройках";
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

    /// A part of the lab, and what to do when it could not be mended.
    pub fn part(&self, part: Part) -> (&'static str, &'static str) {
        match part {
            Part::Clock => (self.part_clock, self.help_clock),
            Part::Disk => (self.part_disk, self.help_disk),
            Part::Memory => (self.part_memory, self.help_memory),
            Part::Kubernetes => ("Kubernetes", self.help_kubernetes),
            Part::Names => (self.part_names, self.help_kubernetes),
            Part::Image => (self.part_image, self.help_image),
            Part::Internet => (self.part_internet, self.help_internet),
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

/// `49 lessons`.
pub fn lessons(language: Language, n: usize) -> String {
    let word = match language {
        Language::English if n == 1 => "lesson",
        Language::English => "lessons",
        Language::Ukrainian => ["урок", "уроки", "уроків"][form(n)],
        Language::Russian => ["урок", "урока", "уроков"][form(n)],
    };
    format!("{n} {word}")
}

/// `3 h 2 min`.
pub fn hours(language: Language, minutes: u32) -> String {
    let (h, min) = match language {
        Language::English => ("h", "min"),
        Language::Ukrainian => ("год", "хв"),
        Language::Russian => ("ч", "мин"),
    };
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} {min}"),
        (n, 0) => format!("{n} {h}"),
        (n, m) => format!("{n} {h} {m} {min}"),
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

/// What a solved task brings: `30 XP`, the same in every language.
pub const POINTS: &str = "XP";

/// `21 days to the exam`.
pub fn days_left(language: Language, n: usize) -> String {
    match language {
        Language::English if n == 1 => "1 day to the exam".into(),
        Language::English => format!("{n} days to the exam"),
        Language::Ukrainian => {
            format!("До іспиту {n} {}", ["день", "дні", "днів"][form(n)])
        }
        Language::Russian => {
            format!("До экзамена {n} {}", ["день", "дня", "дней"][form(n)])
        }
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
            Error::Fetch(it, why) => {
                format!("{} {why}", self.no_extra.replace("{it}", it))
            }
            Error::Failed(why) if without_virtual(why) => format!("{}\n\n{why}", self.no_virtual),
            // The words of another program, which has only its own.
            Error::Failed(_) | Error::Io(_) => error.to_string(),
        }
    }
}

/// Whether another program complains that no virtual machine can run here.
fn without_virtual(why: &str) -> bool {
    let why = why.to_lowercase();
    let signs = [
        "virtualization",
        "virtualisation",
        "vt-x",
        "amd-v",
        "svm",
        "/dev/kvm",
        "hyper-v",
        "hypervisor",
    ];
    signs.iter().any(|sign| why.contains(sign))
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
