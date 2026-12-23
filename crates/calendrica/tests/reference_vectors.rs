//! Vecteurs de référence externes pour les 10 calendriers.
//!
//! Sources : Python `datetime` (grégorien, ISO 8601), dates de fêtes connues
//! (Rosh Hashanah, Pessah, Nowruz, Nouvel An copte/éthiopien), réforme
//! grégorienne de 1582, calendrier républicain.

use calendrica::calendars::{
    coptic, ethiopic, french_republican, hebrew, indian, islamic, persian,
};
use calendrica::julian_day::{
    gregorian_to_julian_day, julian_day_to_gregorian, julian_to_julian_day,
};
use calendrica::{Calendar, CalendarDate, CalendarError, Date, Weekday};

fn greg(y: i32, m: u8, d: u8) -> CalendarDate {
    CalendarDate::new(Calendar::Gregorian, y, m, d).unwrap()
}

#[test]
fn gregorian_reference_dates() {
    // (date, JDN attendu) — vérifiés avec Python datetime.
    let cases: [((i32, u8, u8), i64); 9] = [
        ((1, 1, 1), 1_721_426),
        ((79, 3, 22), 1_749_995),
        ((1582, 10, 15), 2_299_161),
        ((1970, 1, 1), 2_440_588),
        ((2000, 1, 1), 2_451_545),
        ((2024, 3, 20), 2_460_390),
        ((2024, 3, 21), 2_460_391),
        ((2024, 7, 7), 2_460_499),
        ((9999, 12, 31), 5_373_484),
    ];
    for ((y, m, d), jdn) in cases {
        assert_eq!(
            gregorian_to_julian_day(y, u32::from(m), u32::from(d)),
            jdn,
            "{y}-{m}-{d}"
        );
        assert_eq!(
            julian_day_to_gregorian(jdn),
            (y, u32::from(m), u32::from(d))
        );
        assert_eq!(greg(y, m, d).to_julian_day().unwrap(), jdn);
    }
}

#[test]
fn julian_reference_dates() {
    // Réforme grégorienne : le 15 octobre 1582 (grégorien) suit le
    // 4 octobre 1582 (julien).
    assert_eq!(julian_to_julian_day(1582, 10, 4), 2_299_160);
    assert_eq!(julian_to_julian_day(1582, 10, 5), 2_299_161);
    assert_eq!(julian_to_julian_day(1, 1, 1), 1_721_424);
    assert_eq!(julian_to_julian_day(2000, 1, 1), 2_451_558);

    let j = CalendarDate::new(Calendar::Julian, 1582, 10, 5).unwrap();
    assert_eq!(
        j.to_calendar(Calendar::Gregorian).unwrap().date,
        Date::new(1582, 10, 15)
    );

    // En 2000, le décalage est de 13 jours : le 1er janvier julien est le
    // 14 janvier grégorien, donc le 1er janvier grégorien est le 19 décembre
    // 1999 julien.
    let j2000 = CalendarDate::new(Calendar::Julian, 2000, 1, 1).unwrap();
    assert_eq!(
        j2000.to_calendar(Calendar::Gregorian).unwrap().date,
        Date::new(2000, 1, 14)
    );
    let g = greg(2000, 1, 1);
    assert_eq!(
        g.to_calendar(Calendar::Julian).unwrap().date,
        Date::new(1999, 12, 19)
    );

    let g1900 = greg(1900, 3, 1);
    assert_eq!(
        g1900.to_calendar(Calendar::Julian).unwrap().date,
        Date::new(1900, 2, 17)
    );
}

#[test]
fn iso_week_reference_dates() {
    // (date grégorienne, (année ISO, semaine, jour)) — Python isocalendar().
    let cases = [
        ((1970, 1, 1), (1970, 1, 4)),
        ((2000, 1, 1), (1999, 52, 6)),
        ((2004, 12, 31), (2004, 53, 5)),
        ((2005, 1, 1), (2004, 53, 6)),
        ((2015, 12, 31), (2015, 53, 4)),
        ((2016, 1, 1), (2015, 53, 5)),
        ((2019, 12, 30), (2020, 1, 1)),
        ((2020, 12, 31), (2020, 53, 4)),
        ((2021, 1, 1), (2020, 53, 5)),
        ((2024, 3, 20), (2024, 12, 3)),
        ((2026, 12, 23), (2026, 52, 3)),
        ((9999, 12, 31), (9999, 52, 5)),
    ];
    for ((y, m, d), (iy, iw, id)) in cases {
        let g = greg(y, m, d);
        let iso = g.to_calendar(Calendar::IsoWeek).unwrap();
        assert_eq!(
            (iso.date.year, iso.date.month, iso.date.day),
            (iy, iw, id),
            "{y}-{m}-{d}"
        );
        assert_eq!(
            iso.to_calendar(Calendar::Gregorian).unwrap().date,
            Date::new(y, m, d)
        );
    }
    assert_eq!(Calendar::IsoWeek.months_in_year(2020), 53);
    assert_eq!(Calendar::IsoWeek.months_in_year(2021), 52);
    assert_eq!(Calendar::IsoWeek.months_in_year(2024), 52);
}

#[test]
fn hebrew_reference_dates() {
    // Roch Hachana (1 Tishri).
    let cases = [
        ((5784, 7, 1), (2023, 9, 16)),
        ((5785, 7, 1), (2024, 10, 3)),
        ((5786, 7, 1), (2025, 9, 23)),
    ];
    for ((hy, hm, hd), (gy, gm, gd)) in cases {
        let h = CalendarDate::new(Calendar::Hebrew, hy, hm, hd).unwrap();
        assert_eq!(
            h.to_calendar(Calendar::Gregorian).unwrap().date,
            Date::new(gy, gm, gd)
        );
        assert_eq!(
            greg(gy, gm, gd).to_calendar(Calendar::Hebrew).unwrap().date,
            Date::new(hy, hm, hd)
        );
    }

    // Pessah 5784 : 15 Nisan = 23 avril 2024.
    let pessah = CalendarDate::new(Calendar::Hebrew, 5784, 1, 15).unwrap();
    assert_eq!(
        pessah.to_calendar(Calendar::Gregorian).unwrap().date,
        Date::new(2024, 4, 23)
    );

    // Année 5784 embolismique (13 mois) et de longueur 383 (déficiente).
    assert!(hebrew::is_leap_year(5784));
    assert_eq!(hebrew::months_in_year(5784), 13);
    assert_eq!(hebrew::days_in_year(5784), 383);
    assert_eq!(hebrew::days_in_month(5784, 8), Some(29)); // Heshvan
    assert_eq!(hebrew::days_in_month(5784, 9), Some(29)); // Kislev
    assert_eq!(hebrew::days_in_month(5784, 12), Some(30)); // Adar I
    assert_eq!(hebrew::days_in_month(5784, 13), Some(29)); // Adar II
    assert_eq!(hebrew::month_name(5784, 12), Some("Adar I"));
    assert_eq!(hebrew::month_name(5784, 13), Some("Adar II"));
    assert_eq!(hebrew::month_name(5785, 12), Some("Adar"));
    assert_eq!(hebrew::days_in_month(5785, 13), None);

    // 5785 : année régulière de 355 jours ? Vérifié par la longueur calculée.
    assert!(!hebrew::is_leap_year(5785));
    assert_eq!(hebrew::months_in_year(5785), 12);
}

#[test]
fn islamic_reference_dates() {
    // 1 Muharram 1446 = 7 juillet 2024 (calendrier tabulaire).
    let m = CalendarDate::new(Calendar::Islamic, 1446, 1, 1).unwrap();
    assert_eq!(
        m.to_calendar(Calendar::Gregorian).unwrap().date,
        Date::new(2024, 7, 7)
    );
    assert_eq!(
        greg(2024, 7, 7)
            .to_calendar(Calendar::Islamic)
            .unwrap()
            .date,
        Date::new(1446, 1, 1)
    );

    // 1 Ramadan 1446 = 28 février 2025 (tabulaire).
    let ramadan = CalendarDate::new(Calendar::Islamic, 1446, 9, 1).unwrap();
    assert_eq!(
        ramadan.to_calendar(Calendar::Gregorian).unwrap().date,
        Date::new(2025, 2, 28)
    );

    // 1 Muharram 1447 = 26 juin 2025.
    let next = CalendarDate::new(Calendar::Islamic, 1447, 1, 1).unwrap();
    assert_eq!(
        next.to_calendar(Calendar::Gregorian).unwrap().date,
        Date::new(2025, 6, 26)
    );
    assert_eq!(islamic::days_in_year(1446), 354);
    assert_eq!(islamic::days_in_year(1447), 355);

    assert_eq!(islamic::month_name(9), Some("Ramadan"));
    assert_eq!(islamic::days_in_month(1446, 12), Some(29));
    assert_eq!(islamic::days_in_month(1447, 12), Some(30));
}

#[test]
fn persian_reference_dates() {
    // Norouz (1 Farvardin) — dates officielles modernes.
    let cases = [
        ((1399, 1, 1), (2020, 3, 20)),
        ((1400, 1, 1), (2021, 3, 21)),
        ((1402, 1, 1), (2023, 3, 21)),
        ((1403, 1, 1), (2024, 3, 20)),
        ((1404, 1, 1), (2025, 3, 21)),
        ((1405, 1, 1), (2026, 3, 21)),
    ];
    for ((py, pm, pd), (gy, gm, gd)) in cases {
        let p = CalendarDate::new(Calendar::Persian, py, pm, pd).unwrap();
        assert_eq!(
            p.to_calendar(Calendar::Gregorian).unwrap().date,
            Date::new(gy, gm, gd)
        );
        assert_eq!(
            greg(gy, gm, gd)
                .to_calendar(Calendar::Persian)
                .unwrap()
                .date,
            Date::new(py, pm, pd)
        );
    }
    assert!(persian::is_leap_year(1399));
    assert!(persian::is_leap_year(1403));
    assert!(!persian::is_leap_year(1404));
    assert_eq!(persian::days_in_month(1403, 12), Some(30));
    assert_eq!(persian::days_in_month(1404, 12), Some(29));
    assert_eq!(persian::days_in_month(1403, 6), Some(31));
    assert_eq!(persian::days_in_month(1403, 7), Some(30));
    assert_eq!(persian::month_name(1), Some("Farvardin"));
    assert_eq!(persian::month_name(12), Some("Esfand"));
}

#[test]
fn coptic_reference_dates() {
    let cases = [
        ((1739, 1, 1), (2022, 9, 11)),
        ((1740, 1, 1), (2023, 9, 12)),
        ((1741, 1, 1), (2024, 9, 11)),
    ];
    for ((cy, cm, cd), (gy, gm, gd)) in cases {
        let c = CalendarDate::new(Calendar::Coptic, cy, cm, cd).unwrap();
        assert_eq!(
            c.to_calendar(Calendar::Gregorian).unwrap().date,
            Date::new(gy, gm, gd)
        );
        assert_eq!(
            greg(gy, gm, gd).to_calendar(Calendar::Coptic).unwrap().date,
            Date::new(cy, cm, cd)
        );
    }
    assert!(coptic::is_leap_year(1739));
    assert!(!coptic::is_leap_year(1740));
    assert_eq!(coptic::days_in_month(1739, 13), Some(6));
    assert_eq!(coptic::days_in_month(1740, 13), Some(5));
    assert_eq!(coptic::month_name(13), Some("Nasie"));
}

#[test]
fn ethiopic_reference_dates() {
    let cases = [
        ((2015, 1, 1), (2022, 9, 11)),
        ((2016, 1, 1), (2023, 9, 12)),
        ((2017, 1, 1), (2024, 9, 11)),
    ];
    for ((ey, em, ed), (gy, gm, gd)) in cases {
        let e = CalendarDate::new(Calendar::Ethiopic, ey, em, ed).unwrap();
        assert_eq!(
            e.to_calendar(Calendar::Gregorian).unwrap().date,
            Date::new(gy, gm, gd)
        );
        assert_eq!(
            greg(gy, gm, gd)
                .to_calendar(Calendar::Ethiopic)
                .unwrap()
                .date,
            Date::new(ey, em, ed)
        );
    }
    assert!(ethiopic::is_leap_year(2015));
    assert!(!ethiopic::is_leap_year(2016));
    assert_eq!(ethiopic::month_name(1), Some("Meskerem"));
    assert_eq!(ethiopic::month_name(13), Some("Pagume"));
}

#[test]
fn indian_national_reference_dates() {
    let cases = [
        ((1945, 1, 1), (2023, 3, 22)),
        ((1946, 1, 1), (2024, 3, 21)),
        ((1947, 1, 1), (2025, 3, 22)),
    ];
    for ((sy, sm, sd), (gy, gm, gd)) in cases {
        let s = CalendarDate::new(Calendar::IndianNational, sy, sm, sd).unwrap();
        assert_eq!(
            s.to_calendar(Calendar::Gregorian).unwrap().date,
            Date::new(gy, gm, gd)
        );
        assert_eq!(
            greg(gy, gm, gd)
                .to_calendar(Calendar::IndianNational)
                .unwrap()
                .date,
            Date::new(sy, sm, sd)
        );
    }
    assert!(indian::is_leap_year(1946)); // 2024 bissextile
    assert!(!indian::is_leap_year(1945)); // 2023 non bissextile
    assert_eq!(indian::days_in_month(1946, 1), Some(31));
    assert_eq!(indian::days_in_month(1945, 1), Some(30));
    assert_eq!(indian::month_name(1), Some("Chaitra"));
    assert_eq!(indian::month_name(12), Some("Phalguna"));
}

#[test]
fn french_republican_reference_dates() {
    let cases = [
        ((1, 1, 1), (1792, 9, 22)),
        ((2, 1, 1), (1793, 9, 22)),
        ((3, 1, 1), (1794, 9, 22)),
        ((4, 1, 1), (1795, 9, 23)),
        ((14, 1, 1), (1805, 9, 23)),
    ];
    for ((ry, rm, rd), (gy, gm, gd)) in cases {
        let r = CalendarDate::new(Calendar::FrenchRepublican, ry, rm, rd).unwrap();
        assert_eq!(
            r.to_calendar(Calendar::Gregorian).unwrap().date,
            Date::new(gy, gm, gd)
        );
        assert_eq!(
            greg(gy, gm, gd)
                .to_calendar(Calendar::FrenchRepublican)
                .unwrap()
                .date,
            Date::new(ry, rm, rd)
        );
    }
    // Années bissextiles historiques : III, VII, XI.
    assert!(french_republican::is_leap_year(3));
    assert!(french_republican::is_leap_year(7));
    assert!(french_republican::is_leap_year(11));
    assert!(!french_republican::is_leap_year(4));
    assert_eq!(french_republican::days_in_month(3, 13), Some(6));
    assert_eq!(french_republican::days_in_month(4, 13), Some(5));
    assert_eq!(french_republican::month_name(1), Some("Vendémiaire"));
    assert_eq!(french_republican::month_name(13), Some("Sansculottides"));
}

#[test]
fn weekdays_and_arithmetic() {
    assert_eq!(greg(2024, 7, 7).weekday().unwrap(), Weekday::Sunday);
    assert_eq!(greg(2024, 3, 20).weekday().unwrap(), Weekday::Wednesday);
    assert_eq!(greg(2000, 1, 1).weekday().unwrap(), Weekday::Saturday);
    assert_eq!(greg(1970, 1, 1).weekday().unwrap(), Weekday::Thursday);
    assert_eq!(Weekday::Sunday.next(), Weekday::Monday);
    assert_eq!(Weekday::Monday.previous(), Weekday::Sunday);
    assert!(Weekday::Saturday.is_weekend());
    assert!(!Weekday::Friday.is_weekend());

    let d = greg(2024, 3, 20);
    assert_eq!(d.add_days(1).unwrap().date, Date::new(2024, 3, 21));
    assert_eq!(d.add_days(-1).unwrap().date, Date::new(2024, 3, 19));
    assert_eq!(d.add_days(366).unwrap().date, Date::new(2025, 3, 21)); // 2024 bissextile
    assert_eq!(d.add_days(0).unwrap(), d);
    assert_eq!(greg(2024, 3, 21).days_since(&d).unwrap(), 1);
    assert_eq!(d.days_since(&greg(2024, 3, 21)).unwrap(), -1);

    // L'addition conserve le calendrier.
    let h = CalendarDate::new(Calendar::Islamic, 1446, 1, 1).unwrap();
    let h2 = h.add_days(30).unwrap();
    assert_eq!(h2.calendar, Calendar::Islamic);
    assert_eq!(
        h2.to_calendar(Calendar::Gregorian).unwrap().date,
        Date::new(2024, 8, 6)
    );
}

#[test]
fn validation_errors() {
    assert!(matches!(
        CalendarDate::new(Calendar::Gregorian, 2023, 2, 29),
        Err(CalendarError::InvalidDate { .. })
    ));
    assert!(matches!(
        CalendarDate::new(Calendar::Gregorian, 2024, 13, 1),
        Err(CalendarError::InvalidMonth { .. })
    ));
    assert!(matches!(
        CalendarDate::new(Calendar::Gregorian, 2024, 4, 31),
        Err(CalendarError::InvalidDate { .. })
    ));
    assert!(matches!(
        CalendarDate::new(Calendar::Gregorian, 10_000, 1, 1),
        Err(CalendarError::YearOutOfRange { .. })
    ));
    assert!(matches!(
        CalendarDate::new(Calendar::Hebrew, 5785, 13, 1),
        Err(CalendarError::InvalidMonth { .. })
    ));
    assert!(matches!(
        CalendarDate::new(Calendar::Islamic, 1446, 12, 30),
        Err(CalendarError::InvalidDate { .. })
    ));
    let too_early = gregorian_to_julian_day(-10_000, 1, 1);
    assert!(matches!(
        Calendar::Gregorian.from_julian_day(too_early),
        Err(CalendarError::JulianDayOutOfRange { .. })
    ));
    assert!(matches!(
        greg(9999, 12, 31).add_days(1),
        Err(CalendarError::JulianDayOutOfRange { .. })
    ));
    assert!(matches!(
        greg(2024, 1, 1).add_days(i64::MAX),
        Err(CalendarError::Overflow { .. })
    ));

    // Messages d'erreur non vides.
    let err = CalendarDate::new(Calendar::Gregorian, 2023, 2, 29).unwrap_err();
    assert!(err.to_string().contains("2023-02-29"));
}

#[test]
fn date_parsing_and_display() {
    assert_eq!(Date::parse_iso("2024-03-20"), Some(Date::new(2024, 3, 20)));
    assert_eq!(Date::parse_iso("-0044-03-15"), Some(Date::new(-44, 3, 15)));
    assert_eq!(Date::parse_iso("2024-02-30"), None);
    assert_eq!(Date::parse_iso("2024-13-01"), None);
    assert_eq!(Date::parse_iso("2024-3-20"), None);
    assert_eq!(Date::parse_iso("abcd-03-20"), None);
    assert_eq!(Date::parse_iso(""), None);
    assert_eq!(Date::new(2024, 3, 20).to_string(), "2024-03-20");
    assert_eq!(Date::new(-44, 3, 15).to_string(), "-0044-03-15");
    assert_eq!(greg(2024, 3, 20).to_string(), "2024-03-20 [gregorian]");
}

#[test]
fn names_and_metadata() {
    for cal in Calendar::ALL {
        assert!(!cal.name().is_empty());
        assert_eq!(cal.to_string(), cal.name());
        let (min, max) = cal.year_range();
        assert!(min < max);
        assert!(cal.is_supported_year(2024));
        assert!(!cal.is_supported_year(max + 1));
    }
    assert_eq!(Calendar::Gregorian.month_name(2), Some("février"));
    assert_eq!(Calendar::Gregorian.month_name(0), None);
    assert_eq!(Calendar::Gregorian.month_name(13), None);
    assert_eq!(Calendar::Gregorian.days_in_year(2024), Some(366));
    assert_eq!(Calendar::Gregorian.days_in_year(2023), Some(365));
    assert_eq!(Calendar::Gregorian.days_in_year(100_000), None);
    assert_eq!(Calendar::Hebrew.months_in_year(5784), 13);
    assert_eq!(Calendar::Hebrew.month_name_for(5784, 12), Some("Adar I"));
    assert_eq!(Calendar::Hebrew.month_name_for(5785, 12), Some("Adar"));
}
