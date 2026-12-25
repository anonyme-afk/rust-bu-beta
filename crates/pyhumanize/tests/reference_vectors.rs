//! Vecteurs de référence générés avec le paquet Python `humanize` 4.17.0.
//!
//! Chaque cas ci-dessous a été produit par le paquet Python original.
//! Toute divergence avec `humanize` fait échouer ce fichier de test.

use pyhumanize::{
    apnumber, clamp, fractional, intcomma, intword, metric, naturalsize, ordinal, precisedelta,
    scientific, DateTime, Duration, MinimumUnit, SizeStyle, SuppressedUnit,
};

#[test]
fn intcomma_int_reference() {
    assert_eq!(intcomma(0_i64), "0", "intcomma(0)");
    assert_eq!(intcomma(1_i64), "1", "intcomma(1)");
    assert_eq!(intcomma(7_i64), "7", "intcomma(7)");
    assert_eq!(intcomma(100_i64), "100", "intcomma(100)");
    assert_eq!(intcomma(999_i64), "999", "intcomma(999)");
    assert_eq!(intcomma(1000_i64), "1,000", "intcomma(1000)");
    assert_eq!(intcomma(12345_i64), "12,345", "intcomma(12345)");
    assert_eq!(intcomma(1000000_i64), "1,000,000", "intcomma(1000000)");
    assert_eq!(intcomma(1234567_i64), "1,234,567", "intcomma(1234567)");
    assert_eq!(
        intcomma(999999999_i64),
        "999,999,999",
        "intcomma(999999999)"
    );
    assert_eq!(
        intcomma(1000000000_i64),
        "1,000,000,000",
        "intcomma(1000000000)"
    );
    assert_eq!(intcomma(-12345_i64), "-12,345", "intcomma(-12345)");
}

#[test]
fn intcomma_float_reference() {
    assert_eq!(intcomma(0.5_f64), "0.5", "intcomma(0.5)");
    assert_eq!(
        intcomma(1234567.891_f64),
        "1,234,567.891",
        "intcomma(1234567.891)"
    );
    assert_eq!(
        intcomma(1e15_f64),
        "1,000,000,000,000,000.0",
        "intcomma(1e15)"
    );
    assert_eq!(intcomma(1.5e18_f64), "1.5e+18", "intcomma(1.5e18)");
}

#[test]
fn intword_reference() {
    assert_eq!(intword(0.0_f64).unwrap(), "0", "intword(0)");
    assert_eq!(intword(1.0_f64).unwrap(), "1", "intword(1)");
    assert_eq!(intword(100.0_f64).unwrap(), "100", "intword(100)");
    assert_eq!(intword(999.0_f64).unwrap(), "999", "intword(999)");
    assert_eq!(
        intword(1000.0_f64).unwrap(),
        "1.0 thousand",
        "intword(1000)"
    );
    assert_eq!(
        intword(1500.0_f64).unwrap(),
        "1.5 thousand",
        "intword(1500)"
    );
    assert_eq!(
        intword(1000000.0_f64).unwrap(),
        "1.0 million",
        "intword(1000000.0)"
    );
    assert_eq!(
        intword(1500000.0_f64).unwrap(),
        "1.5 million",
        "intword(1500000.0)"
    );
    assert_eq!(
        intword(1000000000.0_f64).unwrap(),
        "1.0 billion",
        "intword(1000000000.0)"
    );
    assert_eq!(
        intword(1000000000000.0_f64).unwrap(),
        "1.0 trillion",
        "intword(1000000000000.0)"
    );
    assert_eq!(
        intword(1000000000000000.0_f64).unwrap(),
        "1.0 quadrillion",
        "intword(1000000000000000.0)"
    );
    assert_eq!(
        intword(1e+18_f64).unwrap(),
        "1.0 quintillion",
        "intword(1e+18)"
    );
    assert_eq!(
        intword(1e+21_f64).unwrap(),
        "1.0 sextillion",
        "intword(1e+21)"
    );
    assert_eq!(
        intword(1.2e+24_f64).unwrap(),
        "1.2 septillion",
        "intword(1.2e+24)"
    );
    assert_eq!(
        intword(1e+27_f64).unwrap(),
        "1.0 octillion",
        "intword(1e+27)"
    );
    assert_eq!(
        intword(1e+30_f64).unwrap(),
        "1.0 nonillion",
        "intword(1e+30)"
    );
    assert_eq!(
        intword(1234567.0_f64).unwrap(),
        "1.2 million",
        "intword(1234567)"
    );
}

#[test]
fn apnumber_reference() {
    assert_eq!(apnumber(-2_i64), "-2", "apnumber(-2)");
    assert_eq!(apnumber(-1_i64), "-1", "apnumber(-1)");
    assert_eq!(apnumber(0_i64), "zero", "apnumber(0)");
    assert_eq!(apnumber(1_i64), "one", "apnumber(1)");
    assert_eq!(apnumber(2_i64), "two", "apnumber(2)");
    assert_eq!(apnumber(3_i64), "three", "apnumber(3)");
    assert_eq!(apnumber(4_i64), "four", "apnumber(4)");
    assert_eq!(apnumber(5_i64), "five", "apnumber(5)");
    assert_eq!(apnumber(6_i64), "six", "apnumber(6)");
    assert_eq!(apnumber(7_i64), "seven", "apnumber(7)");
    assert_eq!(apnumber(8_i64), "eight", "apnumber(8)");
    assert_eq!(apnumber(9_i64), "nine", "apnumber(9)");
    assert_eq!(apnumber(10_i64), "10", "apnumber(10)");
    assert_eq!(apnumber(11_i64), "11", "apnumber(11)");
    assert_eq!(apnumber(12_i64), "12", "apnumber(12)");
}

#[test]
fn ordinal_reference() {
    assert_eq!(ordinal(1_f64), "1st", "ordinal(1)");
    assert_eq!(ordinal(2_f64), "2nd", "ordinal(2)");
    assert_eq!(ordinal(3_f64), "3rd", "ordinal(3)");
    assert_eq!(ordinal(4_f64), "4th", "ordinal(4)");
    assert_eq!(ordinal(11_f64), "11th", "ordinal(11)");
    assert_eq!(ordinal(12_f64), "12th", "ordinal(12)");
    assert_eq!(ordinal(13_f64), "13th", "ordinal(13)");
    assert_eq!(ordinal(21_f64), "21st", "ordinal(21)");
    assert_eq!(ordinal(22_f64), "22nd", "ordinal(22)");
    assert_eq!(ordinal(23_f64), "23rd", "ordinal(23)");
    assert_eq!(ordinal(100_f64), "100th", "ordinal(100)");
    assert_eq!(ordinal(101_f64), "101st", "ordinal(101)");
    assert_eq!(ordinal(111_f64), "111th", "ordinal(111)");
    assert_eq!(ordinal(112_f64), "112th", "ordinal(112)");
    assert_eq!(ordinal(113_f64), "113th", "ordinal(113)");
    assert_eq!(ordinal(1000_f64), "1000th", "ordinal(1000)");
    assert_eq!(ordinal(1001_f64), "1001st", "ordinal(1001)");
    assert_eq!(ordinal(7.5_f64), "7th", "ordinal(7.5)");
}

#[test]
fn fractional_reference() {
    assert_eq!(fractional(0.0_f64), "0", "fractional(0)");
    assert_eq!(fractional(0.5_f64), "1/2", "fractional(0.5)");
    assert_eq!(fractional(0.25_f64), "1/4", "fractional(0.25)");
    assert_eq!(fractional(0.75_f64), "3/4", "fractional(0.75)");
    assert_eq!(fractional(0.125_f64), "1/8", "fractional(0.125)");
    assert_eq!(fractional(1.0_f64), "1", "fractional(1)");
    assert_eq!(fractional(1.5_f64), "1 1/2", "fractional(1.5)");
    assert_eq!(fractional(2.25_f64), "2 1/4", "fractional(2.25)");
    assert_eq!(fractional(100.5_f64), "100 1/2", "fractional(100.5)");
    assert_eq!(fractional(3.75_f64), "3 3/4", "fractional(3.75)");
    assert_eq!(fractional(0.3_f64), "3/10", "fractional(0.3)");
    assert_eq!(
        fractional(1.0_f64 / 3.0),
        "1/3",
        "fractional(0.3333333333333333)"
    );
}

#[test]
fn scientific_reference() {
    assert_eq!(scientific(0.0_f64).unwrap(), "0.00 x 10⁰", "scientific(0)");
    assert_eq!(scientific(1.0_f64).unwrap(), "1.00 x 10⁰", "scientific(1)");
    assert_eq!(
        scientific(0.1_f64).unwrap(),
        "1.00 x 10⁻¹",
        "scientific(0.1)"
    );
    assert_eq!(
        scientific(0.0001_f64).unwrap(),
        "1.00 x 10⁻⁴",
        "scientific(0.0001)"
    );
    assert_eq!(
        scientific(999.0_f64).unwrap(),
        "9.99 x 10²",
        "scientific(999)"
    );
    assert_eq!(
        scientific(1000.0_f64).unwrap(),
        "1.00 x 10³",
        "scientific(1000)"
    );
    assert_eq!(
        scientific(12345.0_f64).unwrap(),
        "1.23 x 10⁴",
        "scientific(12345)"
    );
    assert_eq!(
        scientific(1e-09_f64).unwrap(),
        "1.00 x 10⁻⁹",
        "scientific(1e-09)"
    );
    assert_eq!(
        scientific(6.02e+23_f64).unwrap(),
        "6.02 x 10²³",
        "scientific(6.02e+23)"
    );
}

#[test]
fn clamp_reference() {
    assert_eq!(clamp(123.456, None, None, "{:}"), "123.456");
    assert_eq!(clamp(0.0001, Some(0.01), None, "{:}"), "<0.01");
    assert_eq!(clamp(0.99, None, Some(0.99), "{:.0%}"), "99%");
    assert_eq!(clamp(0.999, None, Some(0.99), "{:.0%}"), ">99%");
    assert_eq!(clamp(5.0, None, Some(1.0), "{:}"), ">1");
}

#[test]
fn metric_reference() {
    assert_eq!(metric(0.0_f64), "0.00", "metric(0)");
    assert_eq!(metric(1.0_f64), "1.00", "metric(1)");
    assert_eq!(metric(999.0_f64), "999", "metric(999)");
    assert_eq!(metric(1000.0_f64), "1.00 k", "metric(1000)");
    assert_eq!(metric(1500.0_f64), "1.50 k", "metric(1500)");
    assert_eq!(metric(1000000.0_f64), "1.00 M", "metric(1000000.0)");
    assert_eq!(metric(1500000.0_f64), "1.50 M", "metric(1500000.0)");
    assert_eq!(metric(1000000000.0_f64), "1.00 G", "metric(1000000000.0)");
    assert_eq!(
        metric(1000000000000.0_f64),
        "1.00 T",
        "metric(1000000000000.0)"
    );
    assert_eq!(metric(0.001_f64), "1.00 m", "metric(0.001)");
    assert_eq!(metric(0.0001_f64), "100 μ", "metric(0.0001)");
    assert_eq!(metric(1e-15_f64), "1.00 f", "metric(1e-15)");
    assert_eq!(metric(1e+18_f64), "1.00 E", "metric(1e+18)");
}

#[test]
fn naturalsize_decimal_reference() {
    assert_eq!(
        naturalsize(0.0_f64, SizeStyle::Decimal, "%.1f"),
        "0 Bytes",
        "naturalsize(0)"
    );
    assert_eq!(
        naturalsize(1.0_f64, SizeStyle::Decimal, "%.1f"),
        "1 Byte",
        "naturalsize(1)"
    );
    assert_eq!(
        naturalsize(300.0_f64, SizeStyle::Decimal, "%.1f"),
        "300 Bytes",
        "naturalsize(300)"
    );
    assert_eq!(
        naturalsize(3000.0_f64, SizeStyle::Decimal, "%.1f"),
        "3.0 kB",
        "naturalsize(3000)"
    );
    assert_eq!(
        naturalsize(3000000.0_f64, SizeStyle::Decimal, "%.1f"),
        "3.0 MB",
        "naturalsize(3000000)"
    );
    assert_eq!(
        naturalsize(3000000000.0_f64, SizeStyle::Decimal, "%.1f"),
        "3.0 GB",
        "naturalsize(3000000000.0)"
    );
    assert_eq!(
        naturalsize(1000000000000.0_f64, SizeStyle::Decimal, "%.1f"),
        "1.0 TB",
        "naturalsize(1000000000000.0)"
    );
    assert_eq!(
        naturalsize(1000000000000000.0_f64, SizeStyle::Decimal, "%.1f"),
        "1.0 PB",
        "naturalsize(1000000000000000.0)"
    );
    assert_eq!(
        naturalsize(1e+18_f64, SizeStyle::Decimal, "%.1f"),
        "1.0 EB",
        "naturalsize(1e+18)"
    );
    assert_eq!(
        naturalsize(1e+21_f64, SizeStyle::Decimal, "%.1f"),
        "1.0 ZB",
        "naturalsize(1e+21)"
    );
}

#[test]
fn naturalsize_binary_reference() {
    assert_eq!(
        naturalsize(0.0_f64, SizeStyle::Binary, "%.1f"),
        "0 Bytes",
        "naturalsize_binary(0)"
    );
    assert_eq!(
        naturalsize(1.0_f64, SizeStyle::Binary, "%.1f"),
        "1 Byte",
        "naturalsize_binary(1)"
    );
    assert_eq!(
        naturalsize(300.0_f64, SizeStyle::Binary, "%.1f"),
        "300 Bytes",
        "naturalsize_binary(300)"
    );
    assert_eq!(
        naturalsize(3000.0_f64, SizeStyle::Binary, "%.1f"),
        "2.9 KiB",
        "naturalsize_binary(3000)"
    );
    assert_eq!(
        naturalsize(3000000.0_f64, SizeStyle::Binary, "%.1f"),
        "2.9 MiB",
        "naturalsize_binary(3000000)"
    );
    assert_eq!(
        naturalsize(3000000000.0_f64, SizeStyle::Binary, "%.1f"),
        "2.8 GiB",
        "naturalsize_binary(3000000000.0)"
    );
    assert_eq!(
        naturalsize(1000000000000.0_f64, SizeStyle::Binary, "%.1f"),
        "931.3 GiB",
        "naturalsize_binary(1000000000000.0)"
    );
    assert_eq!(
        naturalsize(1000000000000000.0_f64, SizeStyle::Binary, "%.1f"),
        "909.5 TiB",
        "naturalsize_binary(1000000000000000.0)"
    );
    assert_eq!(
        naturalsize(1e+18_f64, SizeStyle::Binary, "%.1f"),
        "888.2 PiB",
        "naturalsize_binary(1e+18)"
    );
    assert_eq!(
        naturalsize(1e+21_f64, SizeStyle::Binary, "%.1f"),
        "867.4 EiB",
        "naturalsize_binary(1e+21)"
    );
}

#[test]
fn naturalsize_gnu_reference() {
    assert_eq!(
        naturalsize(1.0_f64, SizeStyle::Gnu, "%.1f"),
        "1B",
        "naturalsize_gnu(1)"
    );
    assert_eq!(
        naturalsize(300.0_f64, SizeStyle::Gnu, "%.1f"),
        "300B",
        "naturalsize_gnu(300)"
    );
    assert_eq!(
        naturalsize(3000.0_f64, SizeStyle::Gnu, "%.1f"),
        "2.9K",
        "naturalsize_gnu(3000)"
    );
    assert_eq!(
        naturalsize(3000000.0_f64, SizeStyle::Gnu, "%.1f"),
        "2.9M",
        "naturalsize_gnu(3000000)"
    );
    assert_eq!(
        naturalsize(3000000000.0_f64, SizeStyle::Gnu, "%.1f"),
        "2.8G",
        "naturalsize_gnu(3000000000.0)"
    );
}

#[test]
fn naturalsize_negative_reference() {
    assert_eq!(
        naturalsize(-300.0_f64, SizeStyle::Decimal, "%.1f"),
        "-300 Bytes",
        "naturalsize_neg(-300)"
    );
    assert_eq!(
        naturalsize(-3000000.0_f64, SizeStyle::Decimal, "%.1f"),
        "-3.0 MB",
        "naturalsize_neg(-3000000)"
    );
}

#[test]
fn naturalsize_format_reference() {
    assert_eq!(
        naturalsize(3000.0_f64, SizeStyle::Decimal, "%.2f"),
        "3.00 kB"
    );
    assert_eq!(
        naturalsize(3000000.0_f64, SizeStyle::Decimal, "%.1f"),
        "3.0 MB"
    );
}

#[test]
fn naturaltime_reference() {
    let now = DateTime::new(2026, 12, 25, 12, 0, 0);
    let check = |seconds: f64, future: bool, expected: &str| {
        let value = if future {
            now + Duration::from_seconds(seconds)
        } else {
            now - Duration::from_seconds(seconds)
        };
        assert_eq!(
            pyhumanize::naturaltime(value, Some(now), false, MinimumUnit::Seconds),
            expected,
            "naturaltime future={future} seconds={seconds}"
        );
    };
    check(0_f64, true, "now");
    check(0_f64, false, "now");
    check(1_f64, true, "a second from now");
    check(1_f64, false, "a second ago");
    check(2_f64, true, "2 seconds from now");
    check(2_f64, false, "2 seconds ago");
    check(30_f64, true, "30 seconds from now");
    check(30_f64, false, "30 seconds ago");
    check(59_f64, true, "59 seconds from now");
    check(59_f64, false, "59 seconds ago");
    check(60_f64, true, "a minute from now");
    check(60_f64, false, "a minute ago");
    check(90_f64, true, "2 minutes from now");
    check(90_f64, false, "2 minutes ago");
    check(119_f64, true, "2 minutes from now");
    check(119_f64, false, "2 minutes ago");
    check(120_f64, true, "2 minutes from now");
    check(120_f64, false, "2 minutes ago");
    check(3599_f64, true, "an hour from now");
    check(3599_f64, false, "an hour ago");
    check(3600_f64, true, "an hour from now");
    check(3600_f64, false, "an hour ago");
    check(3660_f64, true, "an hour from now");
    check(3660_f64, false, "an hour ago");
    check(7199_f64, true, "2 hours from now");
    check(7199_f64, false, "2 hours ago");
    check(7200_f64, true, "2 hours from now");
    check(7200_f64, false, "2 hours ago");
    check(86399_f64, true, "a day from now");
    check(86399_f64, false, "a day ago");
    check(86400_f64, true, "a day from now");
    check(86400_f64, false, "a day ago");
    check(172800_f64, true, "2 days from now");
    check(172800_f64, false, "2 days ago");
    check(2592000_f64, true, "a month from now");
    check(2592000_f64, false, "a month ago");
    check(5184000_f64, true, "2 months from now");
    check(5184000_f64, false, "2 months ago");
    check(31536000_f64, true, "a year from now");
    check(31536000_f64, false, "a year ago");
    check(63072000_f64, true, "2 years from now");
    check(63072000_f64, false, "2 years ago");
    check(315360000_f64, true, "10 years from now");
    check(315360000_f64, false, "10 years ago");
    check(3153600000_f64, true, "100 years from now");
    check(3153600000_f64, false, "100 years ago");
    check(31536000000_f64, true, "1,000 years from now");
    check(31536000000_f64, false, "1,000 years ago");
    check(45_f64, true, "45 seconds from now");
    check(45_f64, false, "45 seconds ago");
    check(3560_f64, true, "59 minutes from now");
    check(3560_f64, false, "59 minutes ago");
    assert_eq!(
        pyhumanize::naturaltime(
            now - Duration::from_seconds(0.5),
            Some(now),
            false,
            MinimumUnit::Milliseconds
        ),
        "500 milliseconds ago"
    );
    assert_eq!(
        pyhumanize::naturaltime(
            now - Duration::from_days(45),
            Some(now),
            false,
            MinimumUnit::Seconds
        ),
        "a month ago"
    );
}

#[test]
fn naturalday_reference() {
    let when = pyhumanize::CivilDate::new(2026, 12, 25);
    assert_eq!(
        pyhumanize::naturalday_with(pyhumanize::CivilDate::new(2026, 12, 22), when),
        "Dec 22"
    );
    assert_eq!(
        pyhumanize::naturalday_with(pyhumanize::CivilDate::new(2026, 12, 23), when),
        "Dec 23"
    );
    assert_eq!(
        pyhumanize::naturalday_with(pyhumanize::CivilDate::new(2026, 12, 24), when),
        "yesterday"
    );
    assert_eq!(
        pyhumanize::naturalday_with(pyhumanize::CivilDate::new(2026, 12, 25), when),
        "today"
    );
    assert_eq!(
        pyhumanize::naturalday_with(pyhumanize::CivilDate::new(2026, 12, 26), when),
        "tomorrow"
    );
    assert_eq!(
        pyhumanize::naturalday_with(pyhumanize::CivilDate::new(2026, 12, 27), when),
        "Dec 27"
    );
    assert_eq!(
        pyhumanize::naturalday_with(pyhumanize::CivilDate::new(2026, 12, 28), when),
        "Dec 28"
    );
}

#[test]
fn naturaldate_reference() {
    let when = pyhumanize::CivilDate::new(2026, 12, 25);
    assert_eq!(
        pyhumanize::naturaldate_with(pyhumanize::CivilDate::new(2025, 11, 20), when),
        "Nov 20 2025"
    );
    assert_eq!(
        pyhumanize::naturaldate_with(pyhumanize::CivilDate::new(2026, 12, 24), when),
        "yesterday"
    );
    assert_eq!(
        pyhumanize::naturaldate_with(pyhumanize::CivilDate::new(2026, 12, 25), when),
        "today"
    );
    assert_eq!(
        pyhumanize::naturaldate_with(pyhumanize::CivilDate::new(2026, 12, 26), when),
        "tomorrow"
    );
    assert_eq!(
        pyhumanize::naturaldate_with(pyhumanize::CivilDate::new(2028, 1, 29), when),
        "Jan 29 2028"
    );
}

#[test]
fn precisedelta_reference() {
    assert_eq!(
        precisedelta(
            Duration::new(2, 3, 30, 0, 0),
            MinimumUnit::Seconds,
            &[],
            "%.2f"
        ),
        "2 days, 3 hours and 30 minutes"
    );
    assert_eq!(
        precisedelta(
            Duration::new(0, 1, 0, 0, 0),
            MinimumUnit::Minutes,
            &[],
            "%.2f"
        ),
        "1 hour"
    );
    assert_eq!(
        precisedelta(
            Duration::new(1, 2, 3, 4, 0),
            MinimumUnit::Seconds,
            &[],
            "%.4f"
        ),
        "1 day, 2 hours, 3 minutes and 4 seconds"
    );
    assert_eq!(
        precisedelta(
            Duration::new(0, 0, 0, 0, 1234),
            MinimumUnit::Microseconds,
            &[],
            "%.2f"
        ),
        "1 millisecond and 234 microseconds"
    );
    assert_eq!(
        precisedelta(
            Duration::new(9, 0, 0, 0, 0),
            MinimumUnit::Seconds,
            &[SuppressedUnit::Days],
            "%.2f"
        ),
        "216 hours"
    );
    assert_eq!(
        precisedelta(
            Duration::new(3, 0, 0, 0, 0),
            MinimumUnit::Months,
            &[],
            "%.2f"
        ),
        "0.10 months"
    );
    assert_eq!(
        precisedelta(
            Duration::new(0, 0, 0, 3661, 0),
            MinimumUnit::Seconds,
            &[],
            "%.2f"
        ),
        "1 hour, 1 minute and 1 second"
    );
    assert_eq!(
        precisedelta(
            Duration::new(0, 25, 0, 0, 0),
            MinimumUnit::Seconds,
            &[],
            "%.2f"
        ),
        "1 day and 1 hour"
    );
}
