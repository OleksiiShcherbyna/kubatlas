//! Days of the calendar, counted since 1970.

use kubatlas_content::Language;

/// The day with this year, month and day of the month. Any month and day may be given: the
/// fourteenth month is the second of the next year.
pub fn day_of(year: i32, month: u32, day: u32) -> i64 {
    let months = i64::from(year) * 12 + i64::from(month) - 1;
    let (year, month) = (months.div_euclid(12), months.rem_euclid(12) + 1);
    // Years that begin in March have the odd day at their end.
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year.rem_euclid(400);
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + i64::from(day) - 1;
    let days = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + days - 719_468
}

/// Year, month and day of the month.
pub fn date_of(day: i64) -> (i32, u32, u32) {
    let days = day + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days.rem_euclid(146_097);
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let part = (5 * of_year + 2) / 153;
    let date = of_year - (153 * part + 2) / 5 + 1;
    let month = if part < 10 { part + 3 } else { part - 9 };
    let year = year + era * 400 + i64::from(month <= 2);
    (year as i32, month as u32, date as u32)
}

/// The same moment as a clock on the wall here shows it: a day begins at midnight of whoever
/// learns, not at that of Greenwich.
pub fn here(at: u64) -> u64 {
    if cfg!(test) {
        return at;
    }
    let moment = i64::try_from(at)
        .ok()
        .and_then(|at| chrono::DateTime::from_timestamp(at, 0));
    let ahead = moment.map_or(0, |m| {
        i64::from(m.with_timezone(&chrono::Local).offset().local_minus_utc())
    });
    at.saturating_add_signed(ahead)
}

/// The day of this moment, counted since 1970.
pub fn today(at: u64) -> u64 {
    here(at) / 86_400
}

/// From 0 for Monday to 6 for Sunday.
pub fn weekday(day: i64) -> usize {
    (day + 3).rem_euclid(7) as usize
}

pub fn weekdays(language: Language) -> [&'static str; 7] {
    match language {
        Language::English => ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
        Language::Ukrainian => ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Нд"],
        Language::Russian => ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"],
    }
}

pub fn month(language: Language, month: u32) -> &'static str {
    const EN: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    const UK: [&str; 12] = [
        "Січень",
        "Лютий",
        "Березень",
        "Квітень",
        "Травень",
        "Червень",
        "Липень",
        "Серпень",
        "Вересень",
        "Жовтень",
        "Листопад",
        "Грудень",
    ];
    const RU: [&str; 12] = [
        "Январь",
        "Февраль",
        "Март",
        "Апрель",
        "Май",
        "Июнь",
        "Июль",
        "Август",
        "Сентябрь",
        "Октябрь",
        "Ноябрь",
        "Декабрь",
    ];
    let names = match language {
        Language::English => EN,
        Language::Ukrainian => UK,
        Language::Russian => RU,
    };
    names[(month.max(1) as usize - 1) % 12]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_and_dates_agree() {
        assert_eq!(day_of(1970, 1, 1), 0);
        assert_eq!(weekday(0), 3, "a Thursday");
        assert_eq!(date_of(day_of(2028, 2, 29)), (2028, 2, 29));
        assert_eq!(day_of(2026, 13, 1), day_of(2027, 1, 1));
        let mut last = (1969, 12, 31);
        for day in 0..40_000 {
            let (y, m, d) = date_of(day);
            assert_eq!(day_of(y, m, d), day);
            assert!((y, m, d) > last);
            last = (y, m, d);
        }
    }
}
