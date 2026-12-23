//! Tests d'intégration de l'API C de `feria` : les fonctions `extern "C"`
//! sont appelées exactement comme le ferait un programme C.

use std::ffi::CStr;
use std::ptr;

use feria_capi::*;

fn new_calendar(country: u32) -> (*mut FeriaCalendar, i32) {
    let mut status = 123;
    let cal = unsafe { feria_calendar_new(country, &mut status) };
    assert!(!cal.is_null());
    assert_eq!(status, FeriaStatus::Ok as i32);
    (cal, status)
}

#[test]
fn holidays_and_business_days_through_c_abi() {
    let (cal, _) = new_calendar(FeriaCountry::France as u32);
    let mut is_holiday = -1;
    let rc = unsafe { feria_is_holiday(cal, 2024, 7, 14, &mut is_holiday) };
    assert_eq!(rc, FeriaStatus::Ok as i32);
    assert_eq!(is_holiday, 1);

    let mut is_business = -1;
    let rc = unsafe { feria_is_business_day(cal, 2024, 7, 14, &mut is_business) };
    assert_eq!(rc, FeriaStatus::Ok as i32);
    assert_eq!(is_business, 0);

    // Pont de l'Ascension 2024 : le 8 mai est férié, le jour ouvré suivant
    // est le 10 mai.
    let mut y = 0;
    let mut m = 0;
    let mut d = 0;
    let rc = unsafe { feria_next_business_day(cal, 2024, 5, 8, &mut y, &mut m, &mut d) };
    assert_eq!(rc, FeriaStatus::Ok as i32);
    assert_eq!((y, m, d), (2024, 5, 10));

    // 10 jours ouvrés après le 1er juillet 2024 → 15 juillet.
    let rc = unsafe { feria_add_business_days(cal, 2024, 7, 1, 10, &mut y, &mut m, &mut d) };
    assert_eq!(rc, FeriaStatus::Ok as i32);
    assert_eq!((y, m, d), (2024, 7, 15));

    // 10 jours ouvrés en arrière → 17 juin 2024.
    let rc = unsafe { feria_add_business_days(cal, 2024, 7, 1, -10, &mut y, &mut m, &mut d) };
    assert_eq!(rc, FeriaStatus::Ok as i32);
    assert_eq!((y, m, d), (2024, 6, 17));

    // Jour ouvré précédent le lundi 20 mai 2024 (Pentecôte) : vendredi 17 mai.
    let rc = unsafe { feria_previous_business_day(cal, 2024, 5, 20, &mut y, &mut m, &mut d) };
    assert_eq!(rc, FeriaStatus::Ok as i32);
    assert_eq!((y, m, d), (2024, 5, 17));

    let mut days = 0;
    let rc = unsafe { feria_business_days_between(cal, 2024, 7, 1, 2024, 7, 15, &mut days) };
    assert_eq!(rc, FeriaStatus::Ok as i32);
    assert_eq!(days, 10);
    let rc = unsafe { feria_business_days_between(cal, 2024, 7, 15, 2024, 7, 1, &mut days) };
    assert_eq!(rc, FeriaStatus::Ok as i32);
    assert_eq!(days, -10);

    unsafe { feria_calendar_free(cal) };
}

#[test]
fn holiday_count_and_names() {
    let (cal, _) = new_calendar(FeriaCountry::France as u32);
    let mut count = 0;
    let rc = unsafe { feria_holiday_count(cal, 2024, &mut count) };
    assert_eq!(rc, FeriaStatus::Ok as i32);
    assert_eq!(count, 11);

    // Longueur du premier nom (« Jour de l'an », 12 octets).
    let mut len = 0;
    let rc = unsafe { feria_holiday_name(cal, 2024, 0, ptr::null_mut(), 0, &mut len) };
    assert_eq!(rc, FeriaStatus::Ok as i32);
    assert_eq!(len, "Jour de l'an".len());

    // Tampon assez grand.
    let mut buf = [0_i8; 64];
    let rc = unsafe { feria_holiday_name(cal, 2024, 0, buf.as_mut_ptr(), buf.len(), &mut len) };
    assert_eq!(rc, FeriaStatus::Ok as i32);
    let name = unsafe { CStr::from_ptr(buf.as_ptr()) }.to_str().unwrap();
    assert_eq!(name, "Jour de l'an");

    // Tampon trop petit : tronqué proprement, NUL terminal, longueur totale.
    let mut small = [0_i8; 5];
    let rc = unsafe { feria_holiday_name(cal, 2024, 0, small.as_mut_ptr(), small.len(), &mut len) };
    assert_eq!(rc, FeriaStatus::Ok as i32);
    assert_eq!(len, "Jour de l'an".len());
    let truncated = unsafe { CStr::from_ptr(small.as_ptr()) }.to_str().unwrap();
    assert_eq!(truncated, "Jour");

    // Index hors bornes.
    let rc = unsafe { feria_holiday_name(cal, 2024, 999, buf.as_mut_ptr(), buf.len(), &mut len) };
    assert_eq!(rc, FeriaStatus::IndexOutOfRange as i32);

    unsafe { feria_calendar_free(cal) };
}

#[test]
fn errors_and_null_safety() {
    // Pays inconnu.
    let mut status = 0;
    let bad = unsafe { feria_calendar_new(42, &mut status) };
    assert!(bad.is_null());
    assert_eq!(status, FeriaStatus::UnknownCountry as i32);

    // Pointeurs nuls.
    assert_eq!(
        unsafe { feria_is_holiday(ptr::null(), 2024, 1, 1, ptr::null_mut()) },
        FeriaStatus::NullPointer as i32
    );
    let (cal, _) = new_calendar(FeriaCountry::UnitedStates as u32);
    assert_eq!(
        unsafe { feria_is_holiday(cal, 2024, 1, 1, ptr::null_mut()) },
        FeriaStatus::NullPointer as i32
    );
    let mut out = 0;
    assert_eq!(
        unsafe { feria_holiday_count(cal, 2024, ptr::null_mut()) },
        FeriaStatus::NullPointer as i32
    );
    let mut m = 0;
    let mut d = 0;
    assert_eq!(
        unsafe { feria_next_business_day(cal, 2024, 1, 1, ptr::null_mut(), &mut m, &mut d) },
        FeriaStatus::NullPointer as i32
    );
    assert_eq!(
        unsafe { feria_holiday_name(cal, 2024, 0, ptr::null_mut(), 5, &mut out) },
        FeriaStatus::NullPointer as i32
    );

    // Dates invalides et hors plage.
    let mut flag = 0;
    assert_eq!(
        unsafe { feria_is_holiday(cal, 2023, 2, 29, &mut flag) },
        FeriaStatus::InvalidDate as i32
    );
    assert_eq!(
        unsafe { feria_is_holiday(cal, 2024, 13, 1, &mut flag) },
        FeriaStatus::InvalidDate as i32
    );
    assert_eq!(
        unsafe { feria_is_holiday(cal, 1500, 1, 1, &mut flag) },
        FeriaStatus::DateOutOfRange as i32
    );
    let mut days = 0;
    assert_eq!(
        unsafe { feria_business_days_between(cal, 2024, 1, 1, 2023, 2, 29, &mut days) },
        FeriaStatus::InvalidDate as i32
    );

    unsafe { feria_calendar_free(cal) };
}

#[test]
fn all_countries_are_constructible() {
    for code in 0..=6 {
        let (cal, _) = new_calendar(code);
        let mut count = 0;
        assert_eq!(
            unsafe { feria_holiday_count(cal, 2024, &mut count) },
            FeriaStatus::Ok as i32
        );
        assert!(count >= 8, "pays {code} : {count} fériés");
        unsafe { feria_calendar_free(cal) };
    }
}
