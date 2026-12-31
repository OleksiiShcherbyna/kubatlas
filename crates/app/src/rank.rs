//! Ranks: every subject has a ladder of its own, and every rung a sign of its own.

use iced::time::{Duration, Instant};

use iced::widget::canvas::{self, Frame, Geometry, LineCap, LineJoin, Path};
use iced::{Color, Event, Point, Rectangle, Renderer, Theme, Vector, mouse};
use kubatlas_content::Language;

use crate::scene::line;
use crate::smooth::{self, Glide, frame};
use crate::theme::{Colors, mix};

/// How many rungs a ladder has.
pub const RUNGS: usize = 8;

/// One rank: what it is called in English, Ukrainian and Russian, and its picture in a field of
/// 24 by 24. How a picture is written says `path`.
struct Rung([&'static str; 3], &'static str);

/// The ranks of a subject.
pub struct Ladder {
    /// How many points each rank takes. The first is there from the beginning.
    pub steps: [u32; RUNGS],
    rungs: [Rung; RUNGS],
    /// How square the sign is: 2 is a circle, and more comes ever closer to a square.
    square: f32,
}

/// Those who run a cluster.
static CLUSTER: Ladder = Ladder {
    steps: [0, 15, 50, 110, 220, 380, 580, 800],
    square: 2.0,
    rungs: [
        // A suitcase.
        Rung(
            ["Newcomer", "Новачок", "Новичок"],
            "M 4 8 L 20 8 L 20 19 L 4 19 Z M 9 8 L 9 5 L 15 5 L 15 8 M 4 13 L 20 13",
        ),
        // The cap of a scholar.
        Rung(
            ["Trainee", "Стажер", "Стажёр"],
            "M 2 9.5 L 12 5 L 22 9.5 L 12 14 Z M 6.5 11.8 L 6.5 16.5 Q 12 20 17.5 16.5 L 17.5 11.8",
        ),
        // A terminal.
        Rung(
            ["Operator", "Оператор", "Оператор"],
            "M 3 5 L 21 5 L 21 19 L 3 19 Z M 6.5 9 L 9.5 12 L 6.5 15 M 12 15 L 17 15",
        ),
        // Two servers.
        Rung(
            ["Administrator", "Адміністратор", "Администратор"],
            "M 4 4 L 20 4 L 20 11 L 4 11 Z M 4 13 L 20 13 L 20 20 L 4 20 Z O 7.7 7.5 0.9 O 7.7 16.5 0.9 M 12 7.5 L 17 7.5 M 12 16.5 L 17 16.5",
        ),
        // A gear.
        Rung(
            ["Engineer", "Інженер", "Инженер"],
            "O 12 12 2.6 O 12 12 6.2 M 12 2.8 L 12 5.8 M 12 18.2 L 12 21.2 M 2.8 12 L 5.8 12 M 18.2 12 L 21.2 12 M 5.5 5.5 L 7.6 7.6 M 16.4 16.4 L 18.5 18.5 M 18.5 5.5 L 16.4 7.6 M 5.5 18.5 L 7.6 16.4",
        ),
        // A voice that reaches everyone.
        Rung(
            ["Lead engineer", "Провідний інженер", "Ведущий инженер"],
            "O 12 12 2.2 M 8 8 Q 4.8 12 8 16 M 16 8 Q 19.2 12 16 16 M 5 5 Q 0 12 5 19 M 19 5 Q 24 12 19 19",
        ),
        // A pair of compasses.
        Rung(
            ["Architect", "Архітектор", "Архитектор"],
            "O 12 5 1.8 M 11.2 6.7 L 5.5 20.5 M 12.8 6.7 L 18.5 20.5 M 7.5 15.6 Q 12 18.2 16.5 15.6",
        ),
        // The wheel of a ship: that is what the Greek word Kubernetes speaks of.
        Rung(
            ["Helmsman", "Стерновий", "Рулевой"],
            "O 12 12 2.2 O 12 12 6.6 M 12 1.8 L 12 9.8 M 12 14.2 L 12 22.2 M 1.8 12 L 9.8 12 M 14.2 12 L 22.2 12 M 4.8 4.8 L 10.4 10.4 M 13.6 13.6 L 19.2 19.2 M 19.2 4.8 L 13.6 10.4 M 10.4 13.6 L 4.8 19.2",
        ),
    ],
};

/// Those who run a port full of containers.
static PORT: Ladder = Ladder {
    steps: [0, 6, 18, 36, 58, 82, 106, 130],
    square: 5.0,
    rungs: [
        // A box.
        Rung(
            ["Loader", "Вантажник", "Грузчик"],
            "M 4 8 L 12 4 L 20 8 L 20 16.5 L 12 20.5 L 4 16.5 Z M 4 8 L 12 12 L 20 8 M 12 12 L 12 20.5",
        ),
        // A hook.
        Rung(
            ["Rigger", "Стропальник", "Стропальщик"],
            "O 12 5 2 M 12 7 L 12 10.5 Q 17.5 11.5 17.5 15.7 Q 17.5 20.5 12 20.5 Q 6.5 20.5 6.5 15.5",
        ),
        // Shelves with something on them.
        Rung(
            ["Storekeeper", "Комірник", "Кладовщик"],
            "M 4 3.5 L 4 20.5 M 20 3.5 L 20 20.5 M 4 11 L 20 11 M 4 19 L 20 19 M 7 11 L 7 6 L 12 6 L 12 11 M 10 19 L 10 14 L 16.5 14 L 16.5 19",
        ),
        // A crane with its load.
        Rung(
            ["Crane operator", "Кранівник", "Крановщик"],
            "M 8 20.5 L 8 3.5 L 21 8 L 3 8 M 5 20.5 L 11 20.5 M 18 8 L 18 12.5 M 15.3 12.5 L 20.7 12.5 L 20.7 16.5 L 15.3 16.5 Z",
        ),
        // A helmet.
        Rung(
            ["Foreman", "Бригадир", "Бригадир"],
            "M 4.5 15.5 Q 4.5 6 12 6 Q 19.5 6 19.5 15.5 M 2.5 15.5 L 21.5 15.5 L 21.5 18.5 L 2.5 18.5 Z M 9.8 6.4 L 9.8 11 M 14.2 6.4 L 14.2 11",
        ),
        // Containers upon each other.
        Rung(
            ["Yard planner", "Диспетчер порту", "Диспетчер порта"],
            "M 2.5 13 L 11.3 13 L 11.3 19.5 L 2.5 19.5 Z M 12.7 13 L 21.5 13 L 21.5 19.5 L 12.7 19.5 Z M 7 5 L 17 5 L 17 11.5 L 7 11.5 Z M 10.3 7 L 10.3 9.5 M 13.7 7 L 13.7 9.5",
        ),
        // An anchor.
        Rung(
            ["Harbour master", "Капітан порту", "Капитан порта"],
            "O 12 4.8 2 M 12 6.8 L 12 20.5 M 8 10 L 16 10 M 3.8 13.5 Q 4.5 20.5 12 20.5 Q 19.5 20.5 20.2 13.5",
        ),
        // A ship with its load.
        Rung(
            ["Head of the port", "Начальник порту", "Начальник порта"],
            "M 2.5 14.5 L 21.5 14.5 L 18.8 20 L 5.2 20 Z M 5 14.5 L 5 10 L 11.5 10 L 11.5 14.5 M 11.5 10 L 11.5 5.5 L 18 5.5 L 18 14.5 M 11.5 10 L 18 10",
        ),
    ],
};

/// Those who write programs in Go, in the burrow of the gopher.
static BURROW: Ladder = Ladder {
    steps: [0, 5, 16, 32, 52, 74, 96, 118],
    square: 3.0,
    rungs: [
        // An empty sheet.
        Rung(
            ["Beginner", "Початківець", "Начинающий"],
            "M 6 3 L 14.5 3 L 19 7.5 L 19 21 L 6 21 Z M 14.5 3 L 14.5 7.5 L 19 7.5",
        ),
        // Two braces.
        Rung(
            ["Apprentice", "Учень", "Ученик"],
            "M 9 4 Q 6 4 6 7 L 6 9.5 Q 6 12 3.5 12 Q 6 12 6 14.5 L 6 17 Q 6 20 9 20 M 15 4 Q 18 4 18 7 L 18 9.5 Q 18 12 20.5 12 Q 18 12 18 14.5 L 18 17 Q 18 20 15 20",
        ),
        // A keyboard.
        Rung(
            ["Programmer", "Програміст", "Программист"],
            "M 2.5 7 L 21.5 7 L 21.5 17.5 L 2.5 17.5 Z O 6.5 10.5 0.7 O 10.2 10.5 0.7 O 13.8 10.5 0.7 O 17.5 10.5 0.7 M 8 14.3 L 16 14.3",
        ),
        // A tick on a list.
        Rung(
            ["Tester of all things", "Випробувач", "Испытатель"],
            "M 5 4 L 19 4 L 19 21 L 5 21 Z M 9 2.8 L 15 2.8 L 15 5.8 L 9 5.8 Z M 8.3 13.5 L 11 16.3 L 15.8 10.3",
        ),
        // Three ways side by side.
        Rung(
            ["Master of channels", "Майстер каналів", "Мастер каналов"],
            "O 4.5 6 1.7 O 4.5 12 1.7 O 4.5 18 1.7 M 6.2 6 Q 13 6 14.5 12 M 6.2 12 L 21 12 M 6.2 18 Q 13 18 14.5 12 M 18 9 L 21 12 L 18 15",
        ),
        // Blocks that hold each other.
        Rung(
            [
                "Builder of services",
                "Будівник сервісів",
                "Строитель сервисов",
            ],
            "M 9 3 L 15 3 L 15 9 L 9 9 Z M 3 15 L 9 15 L 9 21 L 3 21 Z M 15 15 L 21 15 L 21 21 L 15 21 Z M 12 9 L 12 12 M 6 15 L 6 12 L 18 12 L 18 15",
        ),
        // A lamp.
        Rung(
            ["Mentor", "Наставник", "Наставник"],
            "M 9 17 Q 9 14.5 7.3 12.8 Q 5.5 11 5.5 8.8 Q 5.5 3 12 3 Q 18.5 3 18.5 8.8 Q 18.5 11 16.7 12.8 Q 15 14.5 15 17 Z M 9.5 20.5 L 14.5 20.5",
        ),
        // The gopher itself.
        Rung(
            ["Gopher", "Ховрах", "Гофер"],
            "M 5 21 L 5 11 Q 5 4 12 4 Q 19 4 19 11 L 19 21 M 6 7.5 Q 3 7.5 3.6 5 Q 5 3 7.6 5.3 M 18 7.5 Q 21 7.5 20.4 5 Q 19 3 16.4 5.3 O 9 10 2 O 15 10 2 M 11 13.7 L 13 13.7 M 11.2 13.8 L 11.2 16.6 L 12.8 16.6 L 12.8 13.8",
        ),
    ],
};

/// Those who are called at night when something is down.
static WATCH: Ladder = Ladder {
    steps: [0, 5, 10, 20, 30, 40, 50, 60],
    square: 2.6,
    rungs: [
        // A telephone.
        Rung(
            ["On call", "Черговий", "Дежурный"],
            "M 7 2.5 L 17 2.5 L 17 21.5 L 7 21.5 Z M 7 6 L 17 6 M 7 17.5 L 17 17.5 M 11 19.5 L 13 19.5",
        ),
        // A torch and its light.
        Rung(
            ["First on the spot", "Перший на місці", "Первый на месте"],
            "M 3 9.5 L 11 9.5 L 11 14.5 L 3 14.5 Z M 11 9.5 L 14 7.5 L 14 16.5 L 11 14.5 M 17 12 L 21.5 12 M 16.8 8 L 20.5 5.5 M 16.8 16 L 20.5 18.5",
        ),
        // Traces that lead somewhere.
        Rung(
            ["Tracker", "Слідопит", "Следопыт"],
            "O 5 18.5 1.8 O 10 13 1.8 O 14.5 9.5 1.8 O 19 4.8 1.8 M 6.3 17 L 8.7 14.4 M 11.5 12 L 13 10.7 M 15.8 8.2 L 17.7 6.2",
        ),
        // A spanner.
        Rung(
            ["Repairer", "Ремонтник", "Ремонтник"],
            "M 15.5 3 Q 10.5 4.5 12 10 L 3.5 18.5 L 5.8 20.8 L 14.3 12.3 Q 19.5 13.5 21 8.5 L 17.8 10 L 14.3 6.3 Z",
        ),
        // A cross in a circle.
        Rung(
            ["Rescuer", "Рятувальник", "Спасатель"],
            "O 12 12 9 M 10 6.5 L 14 6.5 L 14 10 L 17.5 10 L 17.5 14 L 14 14 L 14 17.5 L 10 17.5 L 10 14 L 6.5 14 L 6.5 10 L 10 10 Z",
        ),
        // A line that goes wild and calms down.
        Rung(
            ["Head of the shift", "Начальник зміни", "Начальник смены"],
            "M 2 12 L 6 12 L 8.5 4.5 L 12.5 19.5 L 15.5 9 L 17 12 L 22 12",
        ),
        // A book with what was learned.
        Rung(
            ["Investigator", "Слідчий", "Следователь"],
            "M 12 6 Q 8 3.5 3 4.5 L 3 18.5 Q 8 17.5 12 20 Q 16 17.5 21 18.5 L 21 4.5 Q 16 3.5 12 6 Z M 12 6 L 12 20",
        ),
        // A lighthouse.
        Rung(
            ["Keeper of the peace", "Хранитель спокою", "Хранитель покоя"],
            "M 9.5 9 L 14.5 9 L 16.5 21 L 7.5 21 Z M 9.5 5 L 14.5 5 L 14.5 9 L 9.5 9 Z M 9.5 5 L 12 2.5 L 14.5 5 M 17.5 7 L 22 7 M 2 7 L 6.5 7 M 8.8 14 L 15.2 14",
        ),
    ],
};

/// Those who know the tools beside Kubernetes.
static SHOP: Ladder = Ladder {
    steps: [0, 8, 18, 30, 45, 62, 80, 100],
    square: 3.2,
    rungs: [
        // A hammer.
        Rung(
            ["Helper", "Помічник", "Помощник"],
            "M 5 4 L 16 4 L 16 9 L 5 9 Z M 9 9 L 9 21 L 12.5 21 L 12.5 9 M 16 5 L 20 7.5 L 16 8.5",
        ),
        // A screwdriver.
        Rung(
            ["Apprentice", "Учень майстра", "Ученик мастера"],
            "M 13.5 3.5 L 20.5 10.5 L 16.5 13 L 11 7.5 Z M 13 10 L 5 18 L 3.5 20.5 L 6 19 L 14 11",
        ),
        // A nut.
        Rung(
            ["Fitter", "Слюсар", "Слесарь"],
            "M 12 2.5 L 20.2 7.2 L 20.2 16.8 L 12 21.5 L 3.8 16.8 L 3.8 7.2 Z O 12 12 4",
        ),
        // A ruler.
        Rung(
            ["Measurer", "Вимірювач", "Измеритель"],
            "M 3 15.5 L 15.5 3 L 21 8.5 L 8.5 21 Z M 7 11.5 L 9 13.5 M 10 8.5 L 13 11.5 M 13 5.5 L 15 7.5",
        ),
        // A cogwheel.
        Rung(
            ["Mechanic", "Механік", "Механик"],
            "O 12 12 6 O 12 12 2.2 M 12 2.5 L 12 6 M 12 18 L 12 21.5 M 2.5 12 L 6 12 M 18 12 L 21.5 12 M 5.3 5.3 L 7.8 7.8 M 16.2 16.2 L 18.7 18.7 M 5.3 18.7 L 7.8 16.2 M 16.2 7.8 L 18.7 5.3",
        ),
        // A pair of compasses.
        Rung(
            ["Designer", "Конструктор", "Конструктор"],
            "O 12 5 2 M 11 6.8 L 5 21 M 13 6.8 L 19 21 M 7.5 15 Q 12 18 16.5 15",
        ),
        // A chest for tools.
        Rung(
            ["Toolmaker", "Інструментальник", "Инструментальщик"],
            "M 3 9 L 21 9 L 21 20 L 3 20 Z M 8 9 L 8 5 L 16 5 L 16 9 M 3 14 L 10 14 M 14 14 L 21 14 M 10 12.5 L 14 12.5 L 14 16 L 10 16 Z",
        ),
        // An anvil.
        Rung(
            [
                "Master of the workshop",
                "Господар майстерні",
                "Хозяин мастерской",
            ],
            "M 2.5 6 L 21.5 6 L 21.5 9 Q 15 10 14.5 14 L 17.5 18.5 L 6.5 18.5 L 9.5 14 Q 9 10.5 2.5 6 Z",
        ),
    ],
};

/// Those who look twice at what others have written.
static DESK: Ladder = Ladder {
    steps: [0, 8, 20, 36, 56, 78, 102, 130],
    square: 2.6,
    rungs: [
        // A sheet of paper.
        Rung(
            ["Reader", "Читач", "Читатель"],
            "M 5 3 L 15 3 L 19 7 L 19 21 L 5 21 Z M 15 3 L 15 7 L 19 7 M 8 11 L 16 11 M 8 15 L 14 15",
        ),
        // A question.
        Rung(
            ["Doubter", "Скептик", "Скептик"],
            "O 12 12 9.3 M 9 9.5 Q 9 6.5 12 6.5 Q 15 6.5 15 9.3 Q 15 11.5 12 12.5 L 12 14 M 12 17 L 12 17.3",
        ),
        // A glass.
        Rung(
            ["Observer", "Спостерігач", "Наблюдатель"],
            "O 10 10 6.5 M 14.8 14.8 L 21 21 M 7 10 Q 7 7 10 7",
        ),
        // A pen.
        Rung(
            ["Editor", "Редактор", "Редактор"],
            "M 4 20 L 5.5 14.5 L 16.5 3.5 L 20.5 7.5 L 9.5 18.5 Z M 14 6 L 18 10 M 5.5 14.5 L 9.5 18.5",
        ),
        // A sieve that lets only the good through.
        Rung(
            ["Inspector", "Інспектор", "Инспектор"],
            "M 3 4 L 21 4 L 14 12.5 L 14 20.5 L 10 18 L 10 12.5 Z",
        ),
        // Scales.
        Rung(
            ["Expert", "Експерт", "Эксперт"],
            "M 12 3 L 12 20 M 7.5 20.5 L 16.5 20.5 M 4.5 6.5 L 19.5 6.5 M 1.8 14 Q 4.8 18 7.8 14 Z M 4.8 6.5 L 1.8 14 M 4.8 6.5 L 7.8 14 M 16.2 14 Q 19.2 18 22.2 14 Z M 19.2 6.5 L 16.2 14 M 19.2 6.5 L 22.2 14",
        ),
        // A shield with a tick.
        Rung(
            ["Guarantor", "Поручитель", "Поручитель"],
            "M 12 2.5 L 20 5.5 L 20 12 Q 20 18.5 12 21.5 Q 4 18.5 4 12 L 4 5.5 Z M 8 12 L 11 15 L 16 9",
        ),
        // A seal with its ribbons.
        Rung(
            [
                "Keeper of the seal",
                "Хранитель печатки",
                "Хранитель печати",
            ],
            "O 12 9 6.5 O 12 9 2.6 M 8 14.5 L 6 21.5 L 9.8 19.5 L 11 15.6 M 16 14.5 L 18 21.5 L 14.2 19.5 L 13 15.6",
        ),
    ],
};

/// The machine room: who keeps a server running.
static ROOM: Ladder = Ladder {
    steps: [0, 8, 20, 36, 56, 80, 108, 138],
    square: 2.6,
    rungs: [
        // The prompt of a shell.
        Rung(
            ["Visitor", "Відвідувач", "Посетитель"],
            "M 3 5 L 21 5 L 21 19 L 3 19 Z M 7 9.5 L 10 12 L 7 14.5 M 12 15 L 16.5 15",
        ),
        // A lamp.
        Rung(
            ["Helper", "Помічник", "Помощник"],
            "O 12 9.5 6 M 9.5 15 L 9.5 18 L 14.5 18 L 14.5 15 M 10.5 21 L 13.5 21 M 10 9.5 L 12 11.5 L 14 9.5",
        ),
        // An oil can.
        Rung(
            ["Stoker", "Кочегар", "Кочегар"],
            "M 12 2.5 Q 19 9 19 14.5 Q 19 21.5 12 21.5 Q 5 21.5 5 14.5 Q 5 11 8 8.5 Q 9 11 10.5 11.5 Q 10 6 12 2.5 Z",
        ),
        // A gauge.
        Rung(
            ["Watchkeeper", "Вахтовий", "Вахтенный"],
            "O 12 12 9 M 12 13 L 16 8 M 5.5 15 L 7.5 14 M 7 6.8 L 8.5 8.4 M 18.5 15 L 16.5 14",
        ),
        // A valve with its wheel.
        Rung(
            ["Mechanic", "Механік", "Механик"],
            "M 3 13 L 9 17 L 9 13 M 3 13 L 3 21 L 9 17 M 21 13 L 15 17 L 9 17 M 21 13 L 21 21 L 15 17 M 12 17 L 12 6 M 6.5 6 L 17.5 6 M 6.5 4 L 6.5 8 M 17.5 4 L 17.5 8",
        ),
        // A gear.
        Rung(
            ["Engineer", "Інженер", "Инженер"],
            "O 12 12 3 O 12 12 7 M 12 5 L 12 2 M 12 19 L 12 22 M 5 12 L 2 12 M 19 12 L 22 12 M 7 7 L 5 5 M 17 7 L 19 5 M 7 17 L 5 19 M 17 17 L 19 19",
        ),
        // A key.
        Rung(
            ["Administrator", "Адміністратор", "Администратор"],
            "O 7.5 12 4.5 M 12 12 L 21.5 12 M 21.5 12 L 21.5 16 M 17.5 12 L 17.5 15",
        ),
        // The root of all: a tree.
        Rung(
            ["Root", "Root", "Root"],
            "M 12 13 L 12 3 M 12 8 L 8 5 M 12 6 L 16 3.5 M 3 13 L 21 13 M 12 13 L 12 21 M 12 15 L 6 20 M 12 15 L 18 20 M 9 17.5 L 9.5 21 M 15 17.5 L 14.5 21",
        ),
    ],
};

/// The harbour office: who sends parcels on their way.
static OFFICE: Ladder = Ladder {
    steps: [0, 8, 20, 36, 54, 76, 100, 126],
    square: 2.6,
    rungs: [
        // A parcel.
        Rung(
            ["Trainee", "Стажер", "Стажёр"],
            "M 4 7 L 20 7 L 20 20 L 4 20 Z M 4 7 L 7 3 L 17 3 L 20 7 M 12 3 L 12 11",
        ),
        // A label with its hole.
        Rung(
            ["Packer", "Пакувальник", "Упаковщик"],
            "M 3 12 L 12 3 L 21 3 L 21 12 L 12 21 Z O 16.5 7.5 1.6",
        ),
        // A lamp with two lights.
        Rung(
            ["Signaller", "Сигнальник", "Сигнальщик"],
            "M 8 2.5 L 16 2.5 L 16 15.5 L 8 15.5 Z O 12 6 1.8 O 12 12 1.8 M 12 15.5 L 12 21.5 M 8 21.5 L 16 21.5",
        ),
        // A belt with its rollers.
        Rung(
            ["Belt master", "Майстер лінії", "Мастер линии"],
            "M 5 14 L 19 14 Q 22 14 22 17 Q 22 20 19 20 L 5 20 Q 2 20 2 17 Q 2 14 5 14 Z O 7 17 1 O 12 17 1 O 17 17 1 M 8 5 L 16 5 L 16 12 L 8 12 Z M 12 5 L 12 8",
        ),
        // Two branches that come together.
        Rung(
            ["Dispatcher", "Диспетчер", "Диспетчер"],
            "O 6 5 2.2 O 6 19 2.2 O 18 9 2.2 M 6 7.2 L 6 16.8 M 18 11.2 Q 18 15 12 15 Q 6 15 6 16.8",
        ),
        // A shield with a keyhole.
        Rung(
            ["Keeper of the keys", "Ключник", "Ключник"],
            "M 12 2.5 L 20 5.5 L 20 12 Q 20 18.5 12 21.5 Q 4 18.5 4 12 L 4 5.5 Z O 12 10 2.2 M 12 12.2 L 12 16.5",
        ),
        // An arrow that finds its way back.
        Rung(
            ["Release engineer", "Реліз-інженер", "Релиз-инженер"],
            "M 7 4 L 3 8 L 7 12 M 3 8 L 14 8 Q 21 8 21 14 Q 21 20 14 20 L 6 20",
        ),
        // A rocket.
        Rung(
            ["Head of launches", "Керівник пусків", "Начальник пусков"],
            "M 12 2 Q 17 7 17 14 L 7 14 Q 7 7 12 2 Z O 12 9 1.8 M 7 11 L 3.5 16 L 7 16 M 17 11 L 20.5 16 L 17 16 M 10 17 L 10 20 M 14 17 L 14 20 M 12 17 L 12 22",
        ),
    ],
};

/// The building office: from the pencil to the whole town.
static SITE: Ladder = Ladder {
    steps: [0, 8, 18, 32, 48, 66, 86, 106],
    square: 2.6,
    rungs: [
        // A pencil.
        Rung(
            ["Sketcher", "Рисувальник", "Рисовальщик"],
            "M 4 20 L 5.5 14.5 L 16.5 3.5 L 20.5 7.5 L 9.5 18.5 Z M 14 6 L 18 10 M 5.5 14.5 L 9.5 18.5",
        ),
        // A ruler.
        Rung(
            ["Surveyor", "Землемір", "Землемер"],
            "M 2.5 8 L 21.5 8 L 21.5 16 L 2.5 16 Z M 6 16 L 6 12.5 M 9 16 L 9 13.8 M 12 16 L 12 12.5 M 15 16 L 15 13.8 M 18 16 L 18 12.5",
        ),
        // Bricks.
        Rung(
            ["Bricklayer", "Муляр", "Каменщик"],
            "M 3 5 L 21 5 L 21 19 L 3 19 Z M 3 9.7 L 21 9.7 M 3 14.3 L 21 14.3 M 12 5 L 12 9.7 M 7.5 9.7 L 7.5 14.3 M 16.5 9.7 L 16.5 14.3 M 12 14.3 L 12 19",
        ),
        // A pair of compasses.
        Rung(
            ["Draughtsman", "Кресляр", "Чертёжник"],
            "O 12 5 2 M 11 6.8 L 6 20 M 13 6.8 L 18 20 M 7.8 15 Q 12 17.5 16.2 15",
        ),
        // A crane.
        Rung(
            ["Crane driver", "Кранівник", "Крановщик"],
            "M 8 21 L 8 3 M 4.5 21 L 11.5 21 M 3 7 L 21 7 M 8 3 L 20 7 M 8 3 L 3 7 M 18 7 L 18 12 M 15.5 12 L 20.5 12 L 20.5 16 L 15.5 16 Z",
        ),
        // A plan with its rooms.
        Rung(
            ["Foreman", "Виконроб", "Прораб"],
            "M 3 4 L 21 4 L 21 20 L 3 20 Z M 12 4 L 12 11 M 3 13 L 9 13 M 14 13 L 21 13 M 14 13 L 14 20",
        ),
        // A house.
        Rung(
            ["Architect", "Архітектор", "Архитектор"],
            "M 3 11 L 12 3.5 L 21 11 M 5.5 9.5 L 5.5 20.5 L 18.5 20.5 L 18.5 9.5 M 10 20.5 L 10 14 L 14 14 L 14 20.5",
        ),
        // A town.
        Rung(
            ["Town planner", "Містобудівник", "Градостроитель"],
            "M 2 21 L 22 21 M 4 21 L 4 10 L 9 10 L 9 21 M 9 21 L 9 4 L 15 4 L 15 21 M 15 21 L 15 12 L 20 12 L 20 21 M 12 7.5 L 12 9 M 12 12 L 12 13.5 M 6.5 13.5 L 6.5 15 M 17.5 15.5 L 17.5 17",
        ),
    ],
};

/// The control room: from the ear on the door to the one who sees it coming.
static GAUGES: Ladder = Ladder {
    steps: [0, 8, 18, 30, 46, 62, 82, 100],
    square: 2.6,
    rungs: [
        // An ear trumpet, wide at its end.
        Rung(
            ["Listener", "Слухач", "Слушатель"],
            "M 4 10 L 9 10 L 18 4 L 18 20 L 9 14 L 4 14 Z M 21 9 Q 22.5 12 21 15",
        ),
        // A thermometer.
        Rung(
            ["Meter reader", "Обхідник", "Обходчик"],
            "M 10 4 L 14 4 L 14 14 L 10 14 Z O 12 17.5 3.8 M 12 17.5 L 12 8 M 16.5 6 L 19 6 M 16.5 9.5 L 19 9.5",
        ),
        // A dial.
        Rung(
            ["Panel operator", "Щитовий", "Щитовой"],
            "O 12 12 9 M 12 12 L 16.5 8 M 5.5 12 L 7.5 12 M 12 5.5 L 12 7.5 M 16.5 12 L 18.5 12",
        ),
        // A bell.
        Rung(
            ["Bell keeper", "Дзвонар", "Звонарь"],
            "M 5 17 Q 7.5 14.5 7.5 9.5 Q 7.5 4.5 12 4.5 Q 16.5 4.5 16.5 9.5 Q 16.5 14.5 19 17 Z M 12 4.5 L 12 2.5 M 10 19.5 Q 12 21.5 14 19.5",
        ),
        // Footprints of a request: points on a winding way.
        Rung(
            ["Tracker", "Слідопит", "Следопыт"],
            "O 5 19 2.2 M 7 18 Q 14 17 11 12.5 Q 8.5 8 16.5 6 O 18.7 5.2 2.2",
        ),
        // A pen on paper.
        Rung(
            ["Chronicler", "Літописець", "Летописец"],
            "M 3 4 L 21 4 L 21 20 L 3 20 Z M 6 14 L 9 14 L 11 7.5 L 13.5 17 L 15.5 11.5 L 18 11.5",
        ),
        // A magnifying glass.
        Rung(
            ["Investigator", "Слідчий", "Следователь"],
            "O 10.5 10.5 6.5 M 15.5 15.5 L 21 21 M 7.5 11 L 9.5 11 L 10.5 8 L 12 13 L 13.5 11",
        ),
        // An eye.
        Rung(
            ["Seer", "Провидець", "Провидец"],
            "M 2 12 Q 12 2 22 12 Q 12 22 2 12 Z O 12 12 3.4 M 12 1.5 L 12 3.5 M 4.5 3.8 L 5.8 5.4 M 19.5 3.8 L 18.2 5.4",
        ),
    ],
};

/// The computing hall: from the one who carries the boxes to the conductor of them all.
static HALL: Ladder = Ladder {
    steps: [0, 8, 16, 28, 40, 54, 70, 84],
    square: 2.6,
    rungs: [
        // A box on a trolley.
        Rung(
            ["Carrier", "Вантажник", "Грузчик"],
            "M 3 4 L 6 4 L 6 17 L 20 17 M 9 6 L 19 6 L 19 14 L 9 14 Z O 8.5 20 1.8 O 17.5 20 1.8",
        ),
        // A cable with its plug.
        Rung(
            ["Cable hand", "Монтер", "Монтёр"],
            "M 8 3 L 8 8 M 16 3 L 16 8 M 5.5 8 L 18.5 8 L 18.5 11 Q 18.5 16 12 16 Q 5.5 16 5.5 11 Z M 12 16 L 12 21.5",
        ),
        // A fan.
        Rung(
            ["Cooler", "Холодильник", "Холодильщик"],
            "O 12 12 9 O 12 12 2 M 12 10 Q 16 8 14 4.5 M 13.8 13 Q 13.6 17.4 17.6 17.4 M 10.2 13 Q 6 11.4 4.8 15",
        ),
        // A ticket out of the machine.
        Rung(
            ["Doorkeeper", "Розпорядник", "Распорядитель"],
            "M 5 3 L 19 3 L 19 21 L 16.7 19 L 14.3 21 L 12 19 L 9.7 21 L 7.3 19 L 5 21 Z M 9 8 L 15 8 M 9 12 L 15 12",
        ),
        // A graphics card.
        Rung(
            ["Card master", "Майстер карт", "Мастер карт"],
            "M 3 6 L 21 6 L 21 17 L 3 17 Z O 9 11.5 3.4 M 15 9 L 18.5 9 M 15 12 L 18.5 12 M 6 17 L 6 20 M 9 17 L 9 20 M 12 17 L 12 20",
        ),
        // Three layers of points that are joined.
        Rung(
            ["Trainer", "Тренер", "Тренер"],
            "O 4.5 7 1.8 O 4.5 17 1.8 O 12 4.5 1.8 O 12 12 1.8 O 12 19.5 1.8 O 19.5 12 1.8 M 6.2 6.4 L 10.3 5 M 6 8 L 10.5 11 M 6 16 L 10.5 13 M 6.2 17.6 L 10.3 19 M 13.2 5.8 L 18.2 10.6 M 13.8 12 L 17.7 12 M 13.2 18.2 L 18.2 13.4",
        ),
        // A balance.
        Rung(
            ["Bookkeeper of tokens", "Скарбник", "Казначей"],
            "M 12 3 L 12 20 M 7 20 L 17 20 M 4 7 L 20 7 M 4 7 L 1.5 13 L 6.5 13 Z M 20 7 L 17.5 13 L 22.5 13 Z",
        ),
        // A conductor's baton and its movement.
        Rung(
            ["Conductor", "Диригент", "Дирижёр"],
            "M 4 20 L 14 8 M 3 17.5 L 6.5 21 M 14 8 Q 20 9 20 4 M 16 13 Q 21.5 13 21.5 8",
        ),
    ],
};

/// The orchard: from the seed to the one who keeps the old kinds.
static ORCHARD: Ladder = Ladder {
    steps: [0, 7, 16, 26, 38, 50, 62, 74],
    square: 2.6,
    rungs: [
        // A seed that opens.
        Rung(
            ["Sower", "Сіяч", "Сеятель"],
            "M 12 21 Q 5 18 7 12 Q 9 8 12 7 Q 15 8 17 12 Q 19 18 12 21 Z M 12 7 L 12 2.5 M 12 5 Q 15 5 16 2.5",
        ),
        // A watering can.
        Rung(
            ["Waterer", "Поливальник", "Поливальщик"],
            "M 6 10 L 15 10 L 15 20 L 6 20 Z M 15 17 L 21 10 M 19.5 8.5 L 22.5 11.5 M 7.5 10 Q 7.5 4 12 4 Q 15 4 15 10",
        ),
        // A young tree with its stake.
        Rung(
            ["Planter", "Садівник", "Садовник"],
            "M 11 21 L 11 9 M 11 13 L 6.5 9.5 M 11 11 L 15 7.5 O 6 7.5 2.4 O 16 5.8 2.4 O 11 6 2.4 M 18.5 21 L 18.5 12 M 11 16 L 18.5 14.5 M 5 21 L 21 21",
        ),
        // Secateurs.
        Rung(
            ["Pruner", "Обрізувач", "Обрезчик"],
            "M 12 11 L 7 21 M 12 11 L 17 21 M 12 11 Q 7 8 8.5 2.5 Q 13 5 12 11 M 12 11 Q 16 8.5 15 3 O 12 11 1.4",
        ),
        // A graft: one branch set into another.
        Rung(
            ["Grafter", "Щепник", "Прививальщик"],
            "M 9 21 L 9 3 M 9 14 Q 16 13 16 6 M 7 11.5 L 11 11.5 M 7 14 L 11 14 M 7 16.5 L 11 16.5 O 17 4.2 1.9",
        ),
        // A basket of apples.
        Rung(
            ["Harvester", "Збирач", "Сборщик урожая"],
            "M 3 12 L 21 12 L 18.5 20.5 L 5.5 20.5 Z M 4 16 L 20 16 O 8 9 2.6 O 13.5 8.4 2.6 O 17.6 10 1.7",
        ),
        // The rings of a trunk.
        Rung(
            ["Reader of rings", "Читач кілець", "Читатель колец"],
            "O 12 12 9.5 O 11.5 12.4 6.4 O 11.2 12.6 3.6 O 11 12.8 1.2 M 12 12.8 L 20 8.5",
        ),
        // An old tree with a wide crown.
        Rung(
            ["Keeper of the orchard", "Хранитель саду", "Хранитель сада"],
            "M 10 21 L 10.6 13 M 14 21 L 13.4 13 M 5 21 L 19 21 M 7 13.5 Q 1.5 12.5 3.5 8 Q 4 4.5 8 5 Q 12 0.5 16 5 Q 20 4.5 20.5 8 Q 22.5 12.5 17 13.5 Z",
        ),
    ],
};

/// The kitchen: from washing up to a star of its own.
static KITCHEN: Ladder = Ladder {
    steps: [0, 8, 18, 30, 43, 57, 72, 86],
    square: 2.6,
    rungs: [
        // A plate with bubbles.
        Rung(
            ["Dishwasher", "Мийник посуду", "Посудомойщик"],
            "O 11 13.5 7.5 O 11 13.5 4.2 O 19 5 1.8 O 15.5 3 1.1 O 20.5 9 1",
        ),
        // A knife on a board.
        Rung(
            ["Kitchen hand", "Помічник кухаря", "Помощник повара"],
            "M 3 17 L 21 17 L 21 20.5 L 3 20.5 Z M 4 13.5 L 14 13.5 Q 14 7 6 6 L 4 6 Z M 14 13.5 L 21 13.5 L 21 10.5 L 14 10.5",
        ),
        // A pot with steam.
        Rung(
            ["Soup cook", "Кухар супів", "Повар супов"],
            "M 4 11 L 20 11 L 19 20.5 L 5 20.5 Z M 4 13.5 L 1.5 13.5 M 20 13.5 L 22.5 13.5 M 9 8 Q 7 6 9 4 Q 11 2.5 9.5 1 M 14.5 8 Q 12.5 6 14.5 4 Q 16.5 2.5 15 1",
        ),
        // A whisk.
        Rung(
            ["Confectioner", "Кондитер", "Кондитер"],
            "M 12 22 L 12 14 M 12 14 Q 5 9 8.5 4 Q 12 0.5 15.5 4 Q 19 9 12 14 Z M 12 14 Q 9.5 8 12 2.2 M 12 14 Q 14.5 8 12 2.2",
        ),
        // A jar with a label.
        Rung(
            ["Pantry keeper", "Комірник кухні", "Хранитель кладовой"],
            "M 7 5.5 L 17 5.5 L 17 2.5 L 7 2.5 Z M 8 5.5 Q 5 7.5 5 10 L 5 21 L 19 21 L 19 10 Q 19 7.5 16 5.5 M 8 12 L 16 12 L 16 17 L 8 17 Z",
        ),
        // An open book of recipes.
        Rung(
            ["Author of recipes", "Автор рецептів", "Автор рецептов"],
            "M 12 6 Q 7 3 2.5 5 L 2.5 19 Q 7 17 12 20 Q 17 17 21.5 19 L 21.5 5 Q 17 3 12 6 L 12 20 M 5.5 9 L 9 9.6 M 5.5 12.5 L 9 13.1 M 15 9.6 L 18.5 9",
        ),
        // A chef's hat.
        Rung(
            ["Head chef", "Шеф-кухар", "Шеф-повар"],
            "M 7 20.5 L 17 20.5 L 17 13 Q 22 11.5 20.5 7.5 Q 18.5 4.5 15.5 6 Q 12 1.5 8.5 6 Q 5.5 4.5 3.5 7.5 Q 2 11.5 7 13 Z M 7 17 L 17 17",
        ),
        // A cloche with a star above it.
        Rung(
            [
                "Master of the house",
                "Господар закладу",
                "Хозяин заведения",
            ],
            "M 3 19 Q 3 10 12 10 Q 21 10 21 19 Z M 1.5 21.5 L 22.5 21.5 M 12 1.5 L 13.2 4.3 L 16 4.6 L 13.9 6.4 L 14.6 9 L 12 7.6 L 9.4 9 L 10.1 6.4 L 8 4.6 L 10.8 4.3 Z",
        ),
    ],
};

/// The archive: from the first card to the memory of the town.
static ARCHIVE: Ladder = Ladder {
    steps: [0, 8, 18, 30, 43, 57, 71, 85],
    square: 2.6,
    rungs: [
        // An index card.
        Rung(
            ["Clerk", "Писар", "Писарь"],
            "M 3 6 L 21 6 L 21 18.5 L 3 18.5 Z M 3 10 L 21 10 M 6 13 L 14 13 M 6 15.7 L 11 15.7",
        ),
        // A rubber stamp.
        Rung(
            ["Registrar", "Реєстратор", "Регистратор"],
            "M 5 20.5 L 19 20.5 M 6 17 L 18 17 L 18 14 L 14.5 14 L 13.8 8.5 L 10.2 8.5 L 9.5 14 L 6 14 Z O 12 5.4 3",
        ),
        // A drawer of cards.
        Rung(
            [
                "Sorter of cards",
                "Сортувальник карток",
                "Сортировщик карточек",
            ],
            "M 3 13 L 21 13 L 21 20.5 L 3 20.5 Z M 5 13 L 5 8 L 19 8 L 19 13 M 7 8 L 7 5 L 17 5 L 17 8 M 9.5 16.7 L 14.5 16.7",
        ),
        // A magnifying glass over lines.
        Rung(
            ["Searcher", "Шукач", "Искатель"],
            "O 10 10 6.8 M 15 15 L 21.5 21.5 M 7 8.5 L 13 8.5 M 7 11.5 L 11.5 11.5",
        ),
        // A pair of scales.
        Rung(
            ["Keeper of the order", "Охоронець ладу", "Хранитель порядка"],
            "M 12 3 L 12 20.5 M 7 20.5 L 17 20.5 M 4 6 L 20 6 M 4 6 L 1.5 13 Q 4 16 6.5 13 Z M 20 6 L 17.5 13 Q 20 16 22.5 13 Z",
        ),
        // A key with a tag.
        Rung(
            [
                "Keeper of the vault",
                "Хранитель сховища",
                "Хранитель хранилища",
            ],
            "O 7 8 4.6 O 7 8 1.5 M 10.5 11 L 20.5 21 M 17 17.5 L 20 14.5 M 14.4 14.9 L 16.6 12.7",
        ),
        // Three disks, one above the other.
        Rung(
            ["Archivist", "Архіваріус", "Архивариус"],
            "M 4 5.5 Q 12 1.5 20 5.5 Q 12 9.5 4 5.5 Z M 4 5.5 L 4 18.5 Q 12 22.5 20 18.5 L 20 5.5 M 4 10 Q 12 14 20 10 M 4 14.3 Q 12 18.3 20 14.3",
        ),
        // An hourglass.
        Rung(
            ["Memory of the town", "Пам’ять міста", "Память города"],
            "M 5 2.5 L 19 2.5 M 5 21.5 L 19 21.5 M 6.5 2.5 Q 6.5 8.5 12 12 Q 17.5 8.5 17.5 2.5 M 6.5 21.5 Q 6.5 15.5 12 12 Q 17.5 15.5 17.5 21.5 M 9 19 Q 12 16 15 19",
        ),
    ],
};

/// The ladder of a subject.
pub fn ladder(subject: &str) -> &'static Ladder {
    match subject {
        "docker" => &PORT,
        "oncall" => &WATCH,
        "review" => &DESK,
        "linux" => &ROOM,
        "cicd" => &OFFICE,
        "terraform" => &SITE,
        "observability" => &GAUGES,
        "ai" => &HALL,
        "git" => &ORCHARD,
        "helm" => &KITCHEN,
        "postgres" => &ARCHIVE,
        "tools" => &SHOP,
        "go" => &BURROW,
        _ => &CLUSTER,
    }
}

impl Ladder {
    /// The rank for so many points, from 0.
    pub fn rank(&self, miles: u32) -> usize {
        self.steps.iter().rposition(|m| *m <= miles).unwrap_or(0)
    }

    pub fn name(&self, language: Language, rank: usize) -> &'static str {
        let Rung([en, uk, ru], _) = &self.rungs[rank.min(RUNGS - 1)];
        match language {
            Language::English => en,
            Language::Ukrainian => uk,
            Language::Russian => ru,
        }
    }

    /// The outline of a sign around the origin, from its top clockwise.
    fn outline(&self, radius: f32) -> Vec<Point> {
        const STEPS: u16 = 96;
        let bow = |v: f32| v.abs().powf(2.0 / self.square).copysign(v) * radius;
        (0..=STEPS)
            .map(|i| {
                let turn = std::f32::consts::TAU * f32::from(i) / f32::from(STEPS);
                Point::new(bow(turn.sin()), bow(-turn.cos()))
            })
            .collect()
    }
}

/// So much of a line through these points, from 0 to 1.
fn stretch(points: &[Point], share: f32) -> Path {
    let steps = || points.windows(2).map(|s| s[0].distance(s[1]));
    let mut left = steps().sum::<f32>() * share;
    Path::new(|p| {
        let Some(first) = points.first() else { return };
        p.move_to(*first);
        for (pair, long) in points.windows(2).zip(steps()) {
            if long >= left {
                p.line_to(pair[0] + (pair[1] - pair[0]) * (left / long.max(0.001)));
                return;
            }
            p.line_to(pair[1]);
            left -= long;
        }
    })
}

fn closed(points: &[Point]) -> Path {
    Path::new(|p| {
        for (i, at) in points.iter().enumerate() {
            if i == 0 {
                p.move_to(*at);
            } else {
                p.line_to(*at);
            }
        }
        p.close();
    })
}

/// How a rank stands with somebody.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Standing {
    /// It is the rank now, and so much of the way to the next one is done.
    Here(f32),
    /// It was passed.
    Passed,
    /// It is still to come.
    Ahead,
}

/// The sign of a rank: its picture on enamel of its colour, and around it a ring that fills up on
/// the way to the next one.
pub struct Badge {
    pub ladder: &'static Ladder,
    pub rank: usize,
    pub standing: Standing,
    pub c: Colors,
    /// It is handed over now: it grows into its place, and its ring runs round.
    pub fresh: bool,
}

#[derive(Default)]
pub struct Shown {
    since: Option<Instant>,
    grown: Glide<f32>,
    ring: Glide<f32>,
}

const GROW: Duration = Duration::from_millis(420);
const RUN: Duration = Duration::from_millis(900);

impl<Message> canvas::Program<Message> for Badge {
    type State = Shown;

    fn update(
        &self,
        state: &mut Shown,
        event: &Event,
        _: Rectangle,
        _: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let at = frame(event).filter(|_| self.fresh)?;
        if state.since.is_none() && !smooth::still() {
            state.grown.step(0.0, at, GROW);
            state.ring.step(0.0, at, RUN);
        }
        state.since.get_or_insert(at);
        let grows = state.grown.step(1.0, at, GROW);
        let runs = state.ring.step(1.0, at, RUN);
        (grows || runs).then(canvas::Action::request_redraw)
    }

    fn draw(
        &self,
        state: &Shown,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let (grown, run) = if self.fresh {
            (state.grown.get(1.0), state.ring.get(1.0))
        } else {
            (1.0, 1.0)
        };
        let mut frame = Frame::new(renderer, bounds.size());
        frame.translate(Vector::new(bounds.width / 2.0, bounds.height / 2.0));
        let size = bounds.width.min(bounds.height);
        self.sign(&mut frame, size * (0.8 + 0.2 * grown), grown, run);
        vec![frame.into_geometry()]
    }
}

impl Badge {
    fn sign(&self, frame: &mut Frame, size: f32, seen: f32, run: f32) {
        let c = &self.c;
        let tone = c.track(self.rank).scale_alpha(seen);
        let thick = (size * 0.06).max(1.8);
        let ring = self.ladder.outline((size - thick) / 2.0);
        let around = |color, wide| {
            line(color, wide)
                .with_line_cap(LineCap::Round)
                .with_line_join(LineJoin::Round)
        };
        let whole = closed(&ring);
        let ink = match self.standing {
            Standing::Here(share) => {
                frame.stroke(&whole, around(c.line.scale_alpha(seen), thick));
                let share = (share * run).min(1.0);
                if share > 0.0 {
                    frame.stroke(&stretch(&ring, share), around(tone, thick));
                }
                c.on_line
            }
            Standing::Passed => {
                frame.stroke(&whole, around(tone, thick));
                c.on_line
            }
            Standing::Ahead => {
                frame.stroke(&whole, around(c.line, 1.2));
                c.mark
            }
        };
        if self.standing != Standing::Ahead {
            // Between the ring and the enamel a little of the ground is seen.
            let plate = size / 2.0 - thick * 2.1;
            let area = c.area(self.rank).scale_alpha(seen);
            frame.fill(&closed(&self.ladder.outline(plate)), area);
            if size >= 40.0 {
                // A fine line near the edge, as it is pressed into metal.
                let edge = self.ladder.outline(plate - (size * 0.035).max(2.0));
                let faint: Color = mix(c.area(self.rank), c.on_line, 0.35);
                frame.stroke(
                    &closed(&edge),
                    around(faint.scale_alpha(seen), (size * 0.012).max(0.8)),
                );
            }
        }
        let Rung(_, picture) = &self.ladder.rungs[self.rank.min(RUNGS - 1)];
        let scale = size * 0.5 / 24.0;
        let wide = (size * 0.034).clamp(1.2, 4.5);
        frame.stroke(&path(picture, scale), around(ink.scale_alpha(seen), wide));
    }
}

/// Reads a picture: `M` and `L` with two numbers, `Q` with four, `O` a circle with its middle and
/// radius, `Z` closes. Its middle comes to where the origin is.
pub fn path(picture: &str, scale: f32) -> Path {
    Path::new(|p| {
        let mut parts = picture.split_whitespace();
        while let Some(order) = parts.next() {
            let mut number = || parts.next().and_then(|n| n.parse::<f32>().ok());
            let mut at = || {
                let (x, y) = (number()?, number()?);
                Some(Point::new((x - 12.0) * scale, (y - 12.0) * scale))
            };
            match order {
                "M" => at().into_iter().for_each(|to| p.move_to(to)),
                "L" => at().into_iter().for_each(|to| p.line_to(to)),
                "Q" => {
                    if let (Some(by), Some(to)) = (at(), at()) {
                        p.quadratic_curve_to(by, to);
                    }
                }
                "O" => {
                    if let (Some(middle), Some(size)) = (at(), number()) {
                        p.circle(middle, size * scale);
                    }
                }
                _ => p.close(),
            }
        }
    })
}

/// Whether a picture can be read to its end.
#[cfg(test)]
pub fn readable(picture: &str) -> bool {
    let mut wanted = 0;
    for part in picture.split_whitespace() {
        if let Ok(n) = part.parse::<f32>() {
            if !(0.0..=25.0).contains(&n) {
                return false;
            }
            wanted -= 1;
        } else {
            if wanted != 0 {
                return false;
            }
            wanted = match part {
                "M" | "L" => 2,
                "O" => 3,
                "Q" => 4,
                "Z" => 0,
                _ => return false,
            };
        }
    }
    wanted == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ladder_goes_up_and_every_picture_can_be_read() {
        for ladder in [
            &CLUSTER, &PORT, &DESK, &ROOM, &OFFICE, &SITE, &GAUGES, &HALL, &ORCHARD, &KITCHEN,
            &ARCHIVE,
        ] {
            assert_eq!(ladder.steps[0], 0);
            assert!(ladder.steps.windows(2).all(|s| s[0] < s[1]));
            for rung in &ladder.rungs {
                assert!(readable(rung.1), "{}", rung.0[0]);
            }
            for language in Language::ALL {
                let names = (0..RUNGS).map(|i| ladder.name(language, i));
                let names: std::collections::BTreeSet<_> = names.collect();
                assert_eq!(names.len(), RUNGS);
            }
        }
    }
}
