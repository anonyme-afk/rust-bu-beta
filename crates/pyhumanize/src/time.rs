//! Temps relatifs lisibles, dans l'esprit de `humanize.naturaltime`,
//! `naturalday`, `naturaldate` et `precisedelta` (humanize 4.17.0).
//!
//! La logique (seuils, arrondis, pluriels, mise en forme « x and y ») est
//! reproduite depuis le code source Python.

use core::fmt;

/// Instant civil (date + heure), équivalent minimal de `datetime.datetime`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DateTime {
    /// Année.
    pub year: i32,
    /// Mois (1..=12).
    pub month: u8,
    /// Jour (1..=31).
    pub day: u8,
    /// Heure (0..=23).
    pub hour: u8,
    /// Minute (0..=59).
    pub minute: u8,
    /// Seconde (0..=59).
    pub second: u8,
    /// Microseconde (0..=999_999).
    pub microsecond: u32,
}

impl DateTime {
    /// Construit un instant civil sans validation.
    #[inline]
    #[must_use]
    pub const fn new(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Self {
        Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
            microsecond: 0,
        }
    }

    /// Microsecondes depuis l'époque julienne (JDN 0), en arithmétique
    /// entière exacte.
    fn to_micros(self) -> i64 {
        let y = i64::from(self.year) - if self.month <= 2 { 1 } else { 0 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = (i64::from(self.month) + 9) % 12;
        let doy = (153 * mp + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let jdn = era * 146_097 + doe - 719_468 + 2_440_588;
        let tod =
            (i64::from(self.hour) * 3600 + i64::from(self.minute) * 60 + i64::from(self.second))
                * 1_000_000
                + i64::from(self.microsecond);
        jdn * 86_400_000_000 + tod
    }

    /// Reconstruit un instant depuis des microsecondes juliennes.
    fn from_micros(total: i64) -> Self {
        let days = total.div_euclid(86_400_000_000);
        let rem = total.rem_euclid(86_400_000_000);
        let (year, month, day) = crate::date_from_julian_day(days);
        let seconds = rem / 1_000_000;
        let microsecond = (rem % 1_000_000) as u32;
        Self {
            year,
            month,
            day,
            hour: (seconds / 3600) as u8,
            minute: ((seconds % 3600) / 60) as u8,
            second: (seconds % 60) as u8,
            microsecond,
        }
    }
}

impl fmt::Display for DateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

/// Durée (équivalent minimal de `datetime.timedelta`) en microsecondes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Duration {
    /// Durée totale en microsecondes.
    pub microseconds: i64,
}

impl Duration {
    /// Construit une durée depuis ses composantes.
    #[inline]
    #[must_use]
    pub fn new(days: i64, hours: i64, minutes: i64, seconds: i64, microseconds: i64) -> Self {
        Self {
            microseconds: (days * 86_400 + hours * 3600 + minutes * 60 + seconds) * 1_000_000
                + microseconds,
        }
    }

    /// Durée correspondant à `seconds` secondes.
    #[inline]
    #[must_use]
    pub fn from_seconds(seconds: f64) -> Self {
        Self {
            microseconds: (seconds * 1_000_000.0).round() as i64,
        }
    }

    /// Découpe en jours entiers, secondes du jour et microsecondes
    /// (comme les attributs `days`, `seconds`, `microseconds` de timedelta).
    fn parts(self) -> (i64, i64, i64) {
        let total = self.microseconds;
        let days = total.div_euclid(86_400_000_000);
        let rest = total.rem_euclid(86_400_000_000);
        let seconds = rest.div_euclid(1_000_000);
        let micros = rest.rem_euclid(1_000_000);
        (days, seconds, micros)
    }

    /// Nombre total de secondes (fractionnaires).
    #[inline]
    #[must_use]
    pub fn total_seconds(self) -> f64 {
        self.microseconds as f64 / 1_000_000.0
    }
}

impl core::ops::Add for Duration {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            microseconds: self.microseconds + rhs.microseconds,
        }
    }
}

impl core::ops::Sub for DateTime {
    type Output = Duration;
    fn sub(self, rhs: Self) -> Duration {
        Duration {
            microseconds: self.to_micros() - rhs.to_micros(),
        }
    }
}

impl core::ops::Add<Duration> for DateTime {
    type Output = Self;
    fn add(self, rhs: Duration) -> Self {
        Self::from_micros(self.to_micros() + rhs.microseconds)
    }
}

impl core::ops::Sub<Duration> for DateTime {
    type Output = Self;
    fn sub(self, rhs: Duration) -> Self {
        Self::from_micros(self.to_micros() - rhs.microseconds)
    }
}

/// Unité minimale affichable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MinimumUnit {
    /// Microsecondes.
    Microseconds,
    /// Millisecondes.
    Milliseconds,
    /// Secondes (défaut).
    #[default]
    Seconds,
    /// Minutes.
    Minutes,
    /// Heures.
    Hours,
    /// Jours.
    Days,
    /// Mois.
    Months,
    /// Années.
    Years,
}

/// Unité de départ d'un [`Duration`] pour [`precisedelta`]
/// (équivalent de `datetime.timedelta` : jours, secondes, microsecondes).
impl Duration {
    /// Construit une durée depuis des semaines.
    #[must_use]
    pub fn from_weeks(weeks: i64) -> Self {
        Self::new(weeks * 7, 0, 0, 0, 0)
    }

    /// Construit une durée depuis des jours.
    #[must_use]
    pub fn from_days(days: i64) -> Self {
        Self::new(days, 0, 0, 0, 0)
    }

    /// Construit une durée depuis des heures.
    #[must_use]
    pub fn from_hours(hours: i64) -> Self {
        Self::new(0, hours, 0, 0, 0)
    }

    /// Construit une durée depuis des minutes.
    #[must_use]
    pub fn from_minutes(minutes: i64) -> Self {
        Self::new(0, 0, minutes, 0, 0)
    }
}

// ---------------------------------------------------------------------------
// naturaltime
// ---------------------------------------------------------------------------

/// Temps relatif lisible, comme `humanize.naturaltime(value, when=…)`.
///
/// Les mois utilisés entre deux années durent 30,5 jours et une année
/// compte 365 jours (convention du paquet Python).
///
/// ```
/// use pyhumanize::{naturaltime, DateTime, Duration, MinimumUnit};
///
/// let now = DateTime::new(2026, 12, 25, 12, 0, 0);
/// let past = now - Duration::from_seconds(45.0);
/// assert_eq!(naturaltime(past, Some(now), false, MinimumUnit::Seconds), "45 seconds ago");
/// assert_eq!(naturaltime(now, Some(now), false, MinimumUnit::Seconds), "now");
/// let future = now + Duration::from_seconds(3600.0);
/// assert_eq!(naturaltime(future, Some(now), false, MinimumUnit::Seconds), "an hour from now");
/// ```
#[must_use]
pub fn naturaltime(
    value: DateTime,
    when: Option<DateTime>,
    _future: bool,
    minimum_unit: MinimumUnit,
) -> String {
    let reference = when.unwrap_or(value);
    let delta = value - reference;
    let future = delta.microseconds > 0;
    // Python : `delta = abs(delta)` avant la décomposition (jours positifs).
    let (days, seconds, micros) = Duration {
        microseconds: delta.microseconds.abs(),
    }
    .parts();
    let text = naturaldelta_parts(days, seconds, micros, true, minimum_unit);
    if text == "a moment" || delta.microseconds == 0 {
        return "now".to_string();
    }
    if future {
        format!("{text} from now")
    } else {
        format!("{text} ago")
    }
}

/// Représente une durée (jours, secondes, microsecondes) en texte naturel.
///
/// Implémente la logique de `humanize.time.naturaldelta` (humanize 4.17.0).
fn naturaldelta_parts(
    days: i64,
    seconds: i64,
    micros: i64,
    use_months: bool,
    minimum_unit: MinimumUnit,
) -> String {
    let delta_days = days;
    let delta_seconds = seconds;
    let delta_micros = micros;

    let years = delta_days / 365;
    let rem_days = delta_days % 365;
    let num_months = (rem_days as f64 / 30.5).round() as i64;

    if years == 0 && rem_days < 1 {
        if delta_seconds == 0 {
            if minimum_unit == MinimumUnit::Microseconds && delta_micros < 1000 {
                return if delta_micros == 1 {
                    "1 microsecond".to_string()
                } else {
                    format!("{delta_micros} microseconds")
                };
            }
            if minimum_unit == MinimumUnit::Milliseconds
                || (minimum_unit == MinimumUnit::Microseconds
                    && (1000..1_000_000).contains(&delta_micros))
            {
                let millis = delta_micros / 1000;
                return if millis == 1 {
                    "1 millisecond".to_string()
                } else {
                    format!("{millis} milliseconds")
                };
            }
            return "a moment".to_string();
        }
        if delta_seconds == 1 {
            return "a second".to_string();
        }
        if delta_seconds < 60 {
            return format!("{delta_seconds} seconds");
        }
        if delta_seconds < 3600 {
            let minutes = (delta_seconds as f64 / 60.0).round() as i64;
            if minutes == 1 {
                return "a minute".to_string();
            }
            if minutes == 60 {
                return "an hour".to_string();
            }
            return format!("{minutes} minutes");
        }
        // delta_seconds >= 3600
        let hours = (delta_seconds as f64 / 3600.0).round() as i64;
        if hours == 1 {
            return "an hour".to_string();
        }
        if hours == 24 {
            return "a day".to_string();
        }
        return format!("{hours} hours");
    } else if years == 0 {
        if rem_days == 1 {
            return "a day".to_string();
        }
        if !use_months || num_months == 0 {
            return format!("{rem_days} days");
        }
        if num_months == 1 {
            return "a month".to_string();
        }
        if num_months == 12 {
            return "a year".to_string();
        }
        return format!("{num_months} months");
    } else if years == 1 {
        if num_months == 0 && rem_days == 0 {
            return "a year".to_string();
        }
        if num_months == 0 {
            return if rem_days == 1 {
                "1 year, 1 day".to_string()
            } else {
                format!("1 year, {rem_days} days")
            };
        }
        if use_months {
            if num_months == 1 {
                return "1 year, 1 month".to_string();
            }
            if num_months == 12 {
                return "2 years".to_string();
            }
            return format!("1 year, {num_months} months");
        }
        return if rem_days == 1 {
            "1 year, 1 day".to_string()
        } else {
            format!("1 year, {rem_days} days")
        };
    }
    // years >= 2
    let years = (delta_days as f64 / 365.0).round() as i64;
    let grouped = crate::number::intcomma(years);
    if years == 1 {
        "1 year".to_string()
    } else {
        format!("{grouped} years")
    }
}

#[cfg(test)]
mod naturaltime_tests {
    use super::*;

    fn now() -> DateTime {
        DateTime::new(2026, 12, 25, 12, 0, 0)
    }

    #[test]
    fn naturaltime_boundaries() {
        let cases: [(f64, &str); 13] = [
            (0.0, "now"),
            (1.0, "a second from now"),
            (2.0, "2 seconds from now"),
            (59.0, "59 seconds from now"),
            (60.0, "a minute from now"),
            (90.0, "2 minutes from now"),
            (3599.0, "an hour from now"),
            (3660.0, "an hour from now"),
            (7199.0, "2 hours from now"),
            (86399.0, "a day from now"),
            (172800.0, "2 days from now"),
            (2_592_000.0, "a month from now"),
            (31_536_000.0, "a year from now"),
        ];
        for (seconds, expected) in cases {
            let future = now() + Duration::from_seconds(seconds);
            assert_eq!(
                naturaltime(future, Some(now()), false, MinimumUnit::Seconds),
                expected,
                "future {seconds}"
            );
            let past = now() - Duration::from_seconds(seconds);
            let expected_past = expected.replace("from now", "ago");
            assert_eq!(
                naturaltime(past, Some(now()), false, MinimumUnit::Seconds),
                expected_past,
                "past {seconds}"
            );
        }
    }

    #[test]
    fn naturaltime_milliseconds_and_years() {
        let n = now();
        let value = n - Duration::from_seconds(0.5);
        assert_eq!(
            naturaltime(value, Some(n), false, MinimumUnit::Milliseconds),
            "500 milliseconds ago"
        );
        let past45d = n - Duration::from_days(45);
        assert_eq!(
            naturaltime(past45d, Some(n), false, MinimumUnit::Seconds),
            "a month ago"
        );
        let past1000y = n - Duration::from_days(365 * 1000);
        assert_eq!(
            naturaltime(past1000y, Some(n), false, MinimumUnit::Seconds),
            "1,000 years ago"
        );
        let past100y = n - Duration::from_days(365 * 100);
        assert_eq!(
            naturaltime(past100y, Some(n), false, MinimumUnit::Seconds),
            "100 years ago"
        );
    }
}

// ---------------------------------------------------------------------------
// naturalday / naturaldate
// ---------------------------------------------------------------------------

/// Jour relatif lisible (`today`, `tomorrow`, `yesterday`, `Dec 22`),
/// comme `humanize.naturalday`.
#[must_use]
pub fn naturalday(value: crate::CivilDate) -> String {
    naturalday_with(value, crate::CivilDate::new(1970, 1, 1))
}

/// [`naturalday`] avec une date de référence explicite.
#[must_use]
pub fn naturalday_with(value: crate::CivilDate, when: crate::CivilDate) -> String {
    let diff = value.to_julian_day() - when.to_julian_day();
    match diff {
        0 => "today".to_string(),
        1 => "tomorrow".to_string(),
        -1 => "yesterday".to_string(),
        _ => format_abbrev_month_day(value),
    }
}

/// Date absolue compacte (`today`, `tomorrow`, `yesterday`, `Dec 22`,
/// `Nov 20 2025` pour une autre année), comme `humanize.naturaldate`.
#[must_use]
pub fn naturaldate(value: crate::CivilDate) -> String {
    naturaldate_with(value, crate::CivilDate::new(1970, 1, 1))
}

/// [`naturaldate`] avec une date de référence explicite.
#[must_use]
pub fn naturaldate_with(value: crate::CivilDate, when: crate::CivilDate) -> String {
    let diff = value.to_julian_day() - when.to_julian_day();
    match diff {
        0 => "today".to_string(),
        1 => "tomorrow".to_string(),
        -1 => "yesterday".to_string(),
        _ => {
            if value.year == when.year {
                format_abbrev_month_day(value)
            } else {
                format!("{} {}", format_abbrev_month_day(value), value.year)
            }
        }
    }
}

fn format_abbrev_month_day(value: crate::CivilDate) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month = MONTHS
        .get(usize::from(value.month).saturating_sub(1))
        .copied()
        .unwrap_or("???");
    format!("{month} {}", value.day)
}

#[cfg(test)]
mod naturalday_tests {
    use super::*;

    #[test]
    fn naturalday_and_naturaldate() {
        let when = crate::CivilDate::new(2026, 12, 25);
        assert_eq!(
            naturalday_with(crate::CivilDate::new(2026, 12, 25), when),
            "today"
        );
        assert_eq!(
            naturalday_with(crate::CivilDate::new(2026, 12, 26), when),
            "tomorrow"
        );
        assert_eq!(
            naturalday_with(crate::CivilDate::new(2026, 12, 24), when),
            "yesterday"
        );
        assert_eq!(
            naturalday_with(crate::CivilDate::new(2026, 12, 22), when),
            "Dec 22"
        );
        assert_eq!(
            naturaldate_with(crate::CivilDate::new(2025, 11, 20), when),
            "Nov 20 2025"
        );
        assert_eq!(
            naturaldate_with(crate::CivilDate::new(2028, 1, 29), when),
            "Jan 29 2028"
        );
    }
}

// ---------------------------------------------------------------------------
// precisedelta
// ---------------------------------------------------------------------------

/// Unités supprimables par [`precisedelta`] (paramètre `suppress` de Python).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SuppressedUnit {
    /// Années.
    Years,
    /// Mois.
    Months,
    /// Semaines.
    Weeks,
    /// Jours.
    Days,
    /// Heures.
    Hours,
    /// Minutes.
    Minutes,
    /// Secondes.
    Seconds,
    /// Millisecondes.
    Milliseconds,
    /// Microsecondes.
    Microseconds,
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Unit {
    Microseconds = 1,
    Milliseconds = 2,
    Seconds = 3,
    Minutes = 4,
    Hours = 5,
    Days = 6,
    Weeks = 7,
    Months = 8,
    Years = 9,
}

fn unit_of(m: MinimumUnit) -> Unit {
    match m {
        MinimumUnit::Microseconds => Unit::Microseconds,
        MinimumUnit::Milliseconds => Unit::Milliseconds,
        MinimumUnit::Seconds => Unit::Seconds,
        MinimumUnit::Minutes => Unit::Minutes,
        MinimumUnit::Hours => Unit::Hours,
        MinimumUnit::Days => Unit::Days,
        MinimumUnit::Months => Unit::Months,
        MinimumUnit::Years => Unit::Years,
    }
}

fn suppressed_of(s: SuppressedUnit) -> Unit {
    match s {
        SuppressedUnit::Years => Unit::Years,
        SuppressedUnit::Months => Unit::Months,
        SuppressedUnit::Weeks => Unit::Weeks,
        SuppressedUnit::Days => Unit::Days,
        SuppressedUnit::Hours => Unit::Hours,
        SuppressedUnit::Minutes => Unit::Minutes,
        SuppressedUnit::Seconds => Unit::Seconds,
        SuppressedUnit::Milliseconds => Unit::Milliseconds,
        SuppressedUnit::Microseconds => Unit::Microseconds,
    }
}

/// Durée détaillée, comme `humanize.precisedelta`.
///
/// `format` est un format Python du type `%0.2f` (comme dans Python).
///
/// ```
/// use pyhumanize::{precisedelta, Duration, MinimumUnit};
///
/// assert_eq!(
///     precisedelta(Duration::new(2, 3, 30, 0, 0), MinimumUnit::Seconds, &[], "%0.2f"),
///     "2 days, 3 hours and 30 minutes"
/// );
/// ```
#[must_use]
pub fn precisedelta(
    value: Duration,
    minimum_unit: MinimumUnit,
    suppress: &[SuppressedUnit],
    format: &str,
) -> String {
    let mut suppress_set: Vec<Unit> = suppress.iter().map(|u| suppressed_of(*u)).collect();
    let mut min_unit = unit_of(minimum_unit);

    // _suitable_minimum_unit : si l'unité minimale est supprimée, on remonte.
    while suppress_set.contains(&min_unit) {
        min_unit = match min_unit {
            Unit::Microseconds => break,
            Unit::Milliseconds => Unit::Microseconds,
            Unit::Seconds => Unit::Milliseconds,
            Unit::Minutes => Unit::Seconds,
            Unit::Hours => Unit::Minutes,
            Unit::Days => Unit::Hours,
            Unit::Weeks => Unit::Days,
            Unit::Months => Unit::Days,
            Unit::Years => Unit::Months,
        };
    }
    // _suppress_lower_units : ajoute toutes les unités plus petites.
    let order = [
        Unit::Microseconds,
        Unit::Milliseconds,
        Unit::Seconds,
        Unit::Minutes,
        Unit::Hours,
        Unit::Days,
        Unit::Weeks,
        Unit::Months,
        Unit::Years,
    ];
    for u in order {
        if u < min_unit && !suppress_set.contains(&u) {
            suppress_set.push(u);
        }
    }

    let (days_in, secs_in, usecs_in) = value.parts();
    // timedelta : jours positifs seulement dans note cas (on prend abs).
    let days_abs = days_in.abs();
    let secs_abs = secs_in.abs();
    let usecs_abs = usecs_in.abs();

    // years, days = quotient_and_remainder(days, 365, YEARS, ...)
    let (years, days) = quotient_remainder(
        days_abs as f64,
        365.0,
        Unit::Years,
        min_unit,
        &suppress_set,
        format,
    );
    let (months, days) =
        quotient_remainder(days, 30.5, Unit::Months, min_unit, &suppress_set, format);
    let secs = days * 24.0 * 3600.0 + secs_abs as f64;
    let (days, secs) = quotient_remainder(
        secs,
        24.0 * 3600.0,
        Unit::Days,
        min_unit,
        &suppress_set,
        format,
    );
    let (hours, secs) =
        quotient_remainder(secs, 3600.0, Unit::Hours, min_unit, &suppress_set, format);
    let (minutes, secs) =
        quotient_remainder(secs, 60.0, Unit::Minutes, min_unit, &suppress_set, format);
    let usecs = secs * 1e6 + usecs_abs as f64;
    let (secs, usecs) =
        quotient_remainder(usecs, 1e6, Unit::Seconds, min_unit, &suppress_set, format);
    let (msecs, usecs) = quotient_remainder(
        usecs,
        1000.0,
        Unit::Milliseconds,
        min_unit,
        &suppress_set,
        format,
    );

    let mut msecs = msecs;
    let mut secs = secs;
    let mut minutes = minutes;
    let mut hours = hours;
    let mut days = days;
    let mut months = months;
    let mut years = years;

    // Promotions après arrondi.
    if msecs >= 1000.0 && !suppress_set.contains(&Unit::Seconds) {
        msecs -= 1000.0;
        secs += 1.0;
    }
    if secs >= 60.0 && !suppress_set.contains(&Unit::Minutes) {
        secs -= 60.0;
        minutes += 1.0;
    }
    if minutes >= 60.0 && !suppress_set.contains(&Unit::Hours) {
        minutes -= 60.0;
        hours += 1.0;
    }
    if hours >= 24.0 && !suppress_set.contains(&Unit::Days) {
        hours -= 24.0;
        days += 1.0;
    }
    if days >= 31.0 && !suppress_set.contains(&Unit::Months) {
        days -= 31.0;
        months += 1.0;
    }
    if months >= 12.0 && !suppress_set.contains(&Unit::Years) {
        months -= 12.0;
        years += 1.0;
    }

    let mut texts: Vec<String> = Vec::new();
    // Unités triées de la plus grande à la plus petite (comme reversed(Unit)).
    // On arrête dès qu'on a traité l'unité minimale.
    #[derive(Clone, Copy)]
    struct Entry {
        unit: Unit,
        value: f64,
        singular: &'static str,
        plural: &'static str,
    }
    let entries = [
        Entry {
            unit: Unit::Years,
            value: years,
            singular: "year",
            plural: "years",
        },
        Entry {
            unit: Unit::Months,
            value: months,
            singular: "month",
            plural: "months",
        },
        Entry {
            unit: Unit::Days,
            value: days,
            singular: "day",
            plural: "days",
        },
        Entry {
            unit: Unit::Hours,
            value: hours,
            singular: "hour",
            plural: "hours",
        },
        Entry {
            unit: Unit::Minutes,
            value: minutes,
            singular: "minute",
            plural: "minutes",
        },
        Entry {
            unit: Unit::Seconds,
            value: secs,
            singular: "second",
            plural: "seconds",
        },
        Entry {
            unit: Unit::Milliseconds,
            value: msecs,
            singular: "millisecond",
            plural: "milliseconds",
        },
        Entry {
            unit: Unit::Microseconds,
            value: usecs,
            singular: "microsecond",
            plural: "microseconds",
        },
    ];
    for e in entries {
        if e.value > 0.0 || (texts.is_empty() && e.unit == min_unit) {
            let is_fractional = e.value.fract() != 0.0;
            if e.unit == min_unit && is_fractional {
                let rendered = sprintf_float(format, e.value);
                texts.push(format!("{rendered} {}", e.plural));
            } else if e.unit == Unit::Years {
                let n = e.value.trunc() as i64;
                let label = if n == 1 { e.singular } else { e.plural };
                texts.push(format!("{} {label}", crate::number::intcomma(n)));
            } else {
                let count = e.value.trunc() as i64;
                let label = if count == 1 { e.singular } else { e.plural };
                texts.push(format!("{count} {label}"));
            }
            if e.unit == min_unit {
                break;
            }
        } else if e.unit == min_unit {
            // Unité minimale à zéro : « 0 seconds » si rien d'autre.
            if texts.is_empty() {
                let rendered = sprintf_float(format, e.value);
                texts.push(format!("{rendered} {}", e.plural));
            }
            break;
        }
    }
    if texts.is_empty() {
        return "0 seconds".to_string();
    }
    if texts.len() == 1 {
        return texts.remove(0);
    }
    let last = texts.pop().unwrap_or_default();
    format!("{} and {last}", texts.join(", "))
}

fn quotient_remainder(
    value: f64,
    divisor: f64,
    unit: Unit,
    min_unit: Unit,
    suppress: &[Unit],
    format: &str,
) -> (f64, f64) {
    if unit == min_unit {
        return (rounding_by_fmt(format, value / divisor), 0.0);
    }
    if suppress.contains(&unit) {
        return (0.0, value);
    }
    let q = (value / divisor).floor();
    let r = value - q * divisor;
    (q, r.trunc())
}

fn rounding_by_fmt(format: &str, value: f64) -> f64 {
    // Reproduit _rounding_by_fmt de humanize : renvoie la valeur arrondie.
    if let Some(rest) = format.strip_prefix("%0.") {
        if let Some(digits) = rest.strip_suffix('f') {
            let digits: usize = digits.parse().unwrap_or(2);
            let factor = 10_f64.powi(digits as i32);
            return (value * factor).round() / factor;
        }
    }
    value
}

fn sprintf_float(format: &str, value: f64) -> String {
    if let Some(rest) = format.strip_prefix("%0.") {
        if let Some(digits) = rest.strip_suffix('f') {
            let digits: usize = digits.parse().unwrap_or(2);
            return format!("{value:.digits$}");
        }
    }
    format!("{value:.2}")
}

#[cfg(test)]
mod precisedelta_tests {
    use super::*;

    #[test]
    fn precisedelta_reference_cases() {
        assert_eq!(
            precisedelta(
                Duration::new(2, 3, 30, 0, 0),
                MinimumUnit::Seconds,
                &[],
                "%0.2f"
            ),
            "2 days, 3 hours and 30 minutes"
        );
        assert_eq!(
            precisedelta(
                Duration::new(0, 1, 0, 0, 0),
                MinimumUnit::Minutes,
                &[],
                "%0.2f"
            ),
            "1 hour"
        );
        assert_eq!(
            precisedelta(
                Duration::new(1, 2, 3, 4, 0),
                MinimumUnit::Seconds,
                &[],
                "%0.4f"
            ),
            "1 day, 2 hours, 3 minutes and 4 seconds"
        );
        assert_eq!(
            precisedelta(
                Duration::new(0, 0, 0, 0, 1234),
                MinimumUnit::Microseconds,
                &[],
                "%0.2f"
            ),
            "1 millisecond and 234 microseconds"
        );
        assert_eq!(
            precisedelta(
                Duration::new(9, 0, 0, 0, 0),
                MinimumUnit::Seconds,
                &[SuppressedUnit::Days],
                "%0.2f"
            ),
            "216 hours"
        );
        assert_eq!(
            precisedelta(
                Duration::new(3, 0, 0, 0, 0),
                MinimumUnit::Months,
                &[],
                "%0.2f"
            ),
            "0.10 months"
        );
        assert_eq!(
            precisedelta(
                Duration::new(0, 0, 0, 3661, 0),
                MinimumUnit::Seconds,
                &[],
                "%0.2f"
            ),
            "1 hour, 1 minute and 1 second"
        );
        assert_eq!(
            precisedelta(
                Duration::new(0, 25, 0, 0, 0),
                MinimumUnit::Seconds,
                &[],
                "%0.2f"
            ),
            "1 day and 1 hour"
        );
    }
}
