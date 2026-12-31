//! What the site itself says, in three languages.

use kubatlas_content::Language;

pub struct Words {
    pub headline: &'static str,
    pub lead: &'static str,
    pub get: &'static str,
    pub here: &'static str,
    pub map_alt: &'static str,
    pub courses: &'static str,
    pub questions: &'static str,
    pub practices: &'static str,
    pub lessons: &'static str,
    pub lesson: &'static str,
    pub picture: &'static str,
    pub picture_practices: &'static str,
    pub right: &'static str,
    pub again: &'static str,
    pub docs: &'static str,
    pub minutes: &'static str,
    pub hint: &'static str,
    pub solution: &'static str,
    pub checked: &'static str,
    pub try_it: &'static str,
    pub yourself: &'static str,
    pub living: &'static str,
    pub living_title: &'static str,
    pub living_lead: &'static str,
    /// What Git, Linux, Docker and Kubernetes look like there.
    pub worlds: [&'static str; 4],
    /// The breakage of the day: its name, and what it is.
    pub daily: [&'static str; 2],
    pub answer: &'static str,
    pub only: &'static str,
    pub points: [(&'static str, &'static str); 6],
    pub levels: [&'static str; 3],
    pub foot: &'static str,
}

const ENGLISH: Words = Words {
    headline: "Learn Kubernetes with your hands",
    lead: "Kubatlas prepares you for CKA, CKAD, CKS, CKNE, KCNA and KCSA on a real cluster on your own computer. Docker and Go are taught too. Here you can try the questions and read the lessons right in the browser.",
    get: "Download",
    here: "Try it here",
    map_alt: "The window of Kubatlas with the map of a course",
    courses: "Courses",
    questions: "Questions",
    practices: "Practices",
    lessons: "Lessons",
    lesson: "Lesson",
    picture: "Each block is a task. Answer a question rightly, and its block lights up. Those with the sign of a terminal are practices.",
    picture_practices: "Each block is a practice. Choose one and read what is to be done.",
    right: "Right answers",
    again: "Begin again",
    docs: "Read more",
    minutes: "min",
    hint: "Hint",
    solution: "Solution and explanation",
    checked: "What the program looks at",
    try_it: "In the program this practice is set up for you in a real cluster, and your work is checked there point by point.",
    yourself: "Try it yourself",
    living: "Open the living lesson",
    living_title: "Lessons you can touch",
    living_lead: "Type a real command or press a ready one, and the picture answers at once. Nothing to install, nothing can break.",
    worlds: [
        "Git grows like an apple tree",
        "Linux lives among ice floes",
        "Docker is a harbor",
        "Kubernetes is an apiary",
    ],
    daily: [
        "Breakage of the day",
        "One fault a day, the same for everybody: only the complaint is told. Find it, mend it, and send your result to a friend.",
    ],
    answer: "Show the answer",
    only: "What only the program can do",
    points: [
        (
            "A real cluster",
            "Kubernetes in a virtual machine or in Docker, set up with one button. A terminal is beside it.",
        ),
        (
            "A check, point by point",
            "The state of the cluster is looked at, not what you have typed. Every right way counts.",
        ),
        (
            "Practice exams",
            "With the clock, the weights of the topics and the rules of the real one.",
        ),
        (
            "On call",
            "Something is broken in the middle of the night. Find it and mend it.",
        ),
        (
            "Real tools",
            "Istio, Cilium, Kyverno, cert-manager, Falco, Prometheus, Grafana, Argo CD, Kueue, OpenTofu and OpenTelemetry.",
        ),
        (
            "Your progress",
            "Repetition at the right time, weak topics, ranks. All of it stays on your computer.",
        ),
    ],
    levels: ["easy", "medium", "hard"],
    foot: "Free and open source, Apache 2.0. This page needs no JavaScript, keeps no cookies and remembers nothing.",
};

const RUSSIAN: Words = Words {
    headline: "Учите Kubernetes руками",
    lead: "Kubatlas готовит к CKA, CKAD, CKS, CKNE, KCNA и KCSA на настоящем кластере прямо на вашем компьютере. Есть и курсы по Docker и Go. Здесь можно попробовать вопросы и почитать уроки прямо в браузере.",
    get: "Скачать",
    here: "Попробовать здесь",
    map_alt: "Окно Kubatlas с картой курса",
    courses: "Курсы",
    questions: "Вопросы",
    practices: "Практики",
    lessons: "Уроки",
    lesson: "Урок",
    picture: "Каждый блок это задание. Ответите на вопрос верно, и его блок загорится. Со знаком терминала практики.",
    picture_practices: "Каждый блок это практика. Выберите любую и прочтите, что нужно сделать.",
    right: "Верных ответов",
    again: "Начать заново",
    docs: "Подробнее",
    minutes: "мин",
    hint: "Подсказка",
    solution: "Решение и объяснение",
    checked: "Что проверяет программа",
    try_it: "В программе эта практика уже подготовлена в настоящем кластере, и работу там проверяют по пунктам.",
    yourself: "Попробуйте сами",
    living: "Открыть живой урок",
    living_title: "Уроки, которые можно потрогать",
    living_lead: "Введите настоящую команду или нажмите готовую, и картина ответит сразу. Ничего ставить не нужно, ничего не сломается.",
    worlds: [
        "Git растёт как яблоня",
        "Linux лежит во льдах",
        "Docker это гавань",
        "Kubernetes это пасека",
    ],
    daily: [
        "Авария дня",
        "Каждый день одна поломка, одинаковая для всех: известна только жалоба. Найдите, почините и отправьте результат другу.",
    ],
    answer: "Показать ответ",
    only: "Что умеет только программа",
    points: [
        (
            "Настоящий кластер",
            "Kubernetes в виртуальной машине или в Docker, одной кнопкой. Рядом терминал.",
        ),
        (
            "Проверка по пунктам",
            "Программа смотрит на состояние кластера, а не на то, что вы набрали. Подойдёт любой верный путь.",
        ),
        (
            "Пробные экзамены",
            "С часами, весом тем и правилами настоящего.",
        ),
        (
            "Дежурство",
            "Среди ночи что-то сломалось. Найдите и почините.",
        ),
        (
            "Настоящие инструменты",
            "Istio, Cilium, Kyverno, cert-manager, Falco, Prometheus, Grafana, Argo CD, Kueue, OpenTofu и OpenTelemetry.",
        ),
        (
            "Ваш прогресс",
            "Повторение вовремя, слабые темы, звания. Всё остаётся на вашем компьютере.",
        ),
    ],
    levels: ["легко", "средне", "сложно"],
    foot: "Свободная программа с открытым кодом, Apache 2.0. Эта страница обходится без JavaScript и cookie и ничего не запоминает.",
};

const UKRAINIAN: Words = Words {
    headline: "Вивчайте Kubernetes руками",
    lead: "Kubatlas готує до CKA, CKAD, CKS, CKNE, KCNA і KCSA на справжньому кластері просто на вашому комп’ютері. Є й курси з Docker і Go. Тут можна спробувати питання й почитати уроки просто в браузері.",
    get: "Завантажити",
    here: "Спробувати тут",
    map_alt: "Вікно Kubatlas із мапою курсу",
    courses: "Курси",
    questions: "Питання",
    practices: "Практики",
    lessons: "Уроки",
    lesson: "Урок",
    picture: "Кожен блок це завдання. Відповісте на питання правильно, і його блок засвітиться. Зі знаком термінала практики.",
    picture_practices: "Кожен блок це практика. Виберіть будь-яку й прочитайте, що треба зробити.",
    right: "Правильних відповідей",
    again: "Почати заново",
    docs: "Докладніше",
    minutes: "хв",
    hint: "Підказка",
    solution: "Розв’язок і пояснення",
    checked: "Що перевіряє програма",
    try_it: "У програмі ця практика вже підготовлена в справжньому кластері, і роботу там перевіряють за пунктами.",
    yourself: "Спробуйте самі",
    living: "Відкрити живий урок",
    living_title: "Уроки, яких можна торкнутися",
    living_lead: "Введіть справжню команду або натисніть готову, і картина відповість одразу. Нічого не треба ставити, нічого не зламається.",
    worlds: [
        "Git росте як яблуня",
        "Linux лежить у кригах",
        "Docker це гавань",
        "Kubernetes це пасіка",
    ],
    daily: [
        "Аварія дня",
        "Щодня одна поломка, однакова для всіх: відома лише скарга. Знайдіть, полагодьте й надішліть результат другові.",
    ],
    answer: "Показати відповідь",
    only: "Що вміє лише програма",
    points: [
        (
            "Справжній кластер",
            "Kubernetes у віртуальній машині або в Docker, однією кнопкою. Поруч термінал.",
        ),
        (
            "Перевірка за пунктами",
            "Програма дивиться на стан кластера, а не на те, що ви набрали. Підійде будь-який правильний шлях.",
        ),
        (
            "Пробні іспити",
            "З годинником, вагою тем і правилами справжнього.",
        ),
        (
            "Чергування",
            "Серед ночі щось зламалося. Знайдіть і полагодьте.",
        ),
        (
            "Справжні інструменти",
            "Istio, Cilium, Kyverno, cert-manager, Falco, Prometheus, Grafana, Argo CD, Kueue, OpenTofu і OpenTelemetry.",
        ),
        (
            "Ваш прогрес",
            "Повторення вчасно, слабкі теми, звання. Усе лишається на вашому комп’ютері.",
        ),
    ],
    levels: ["легко", "середньо", "складно"],
    foot: "Вільна програма з відкритим кодом, Apache 2.0. Ця сторінка обходиться без JavaScript і cookie та нічого не запам’ятовує.",
};

pub fn of(language: Language) -> Words {
    match language {
        Language::English => ENGLISH,
        Language::Russian => RUSSIAN,
        Language::Ukrainian => UKRAINIAN,
    }
}
