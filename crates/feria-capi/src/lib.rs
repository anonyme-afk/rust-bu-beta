//! # feria-capi
//!
//! Interface C stable (FFI) pour le crate [`feria`].
//!
//! ## Conventions
//!
//! - Toutes les fonctions retournent un code [`FeriaStatus`] (`0` = succès,
//!   négatif = erreur) sauf les constructeurs qui retournent un pointeur
//!   opaque (`NULL` en cas d'échec, code dans `out_status`) et `free`.
//! - Aucun pointeur n'est jamais déréférencé sans vérification de nullité.
//! - Toutes les fonctions sont protégées par `catch_unwind` : une panique
//!   interne ne traverse jamais la frontière C (`FERIA_PANIC`).
//! - Les chaînes sont en UTF-8, terminées par NUL ; les fonctions d'écriture
//!   de texte suivent la convention `snprintf` (troncature sûre, longueur
//!   totale retournée dans `out_len`).
//! - Les objets sont libérés avec la fonction `*_free` correspondante.
//!
//! L'en-tête C correspondant est `include/feria.h`.

#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

use core::ffi::c_char;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;

use feria::{Country, Date, HolidayCalendar};

/// Code de statut retourné par les fonctions de l'API C.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeriaStatus {
    /// Succès.
    Ok = 0,
    /// Un pointeur requis était nul.
    NullPointer = -1,
    /// Date invalide (mois ou jour hors bornes).
    InvalidDate = -2,
    /// Année hors de la plage supportée (1583 à 4099).
    DateOutOfRange = -3,
    /// Code pays inconnu.
    UnknownCountry = -4,
    /// Une panique interne a été interceptée.
    Panic = -5,
    /// Index de jour férié hors bornes.
    IndexOutOfRange = -6,
}

/// Pays supportés (mêmes valeurs numériques que dans `feria.h`).
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeriaCountry {
    /// France.
    France = 0,
    /// Allemagne (fédéral).
    Germany = 1,
    /// États-Unis (fédéral).
    UnitedStates = 2,
    /// Royaume-Uni (Angleterre & Pays de Galles).
    UnitedKingdom = 3,
    /// Espagne.
    Spain = 4,
    /// Italie.
    Italy = 5,
    /// Belgique.
    Belgium = 6,
}

impl FeriaCountry {
    fn from_code(code: u32) -> Option<Country> {
        match code {
            0 => Some(Country::France),
            1 => Some(Country::Germany),
            2 => Some(Country::UnitedStates),
            3 => Some(Country::UnitedKingdom),
            4 => Some(Country::Spain),
            5 => Some(Country::Italy),
            6 => Some(Country::Belgium),
            _ => None,
        }
    }
}

/// Calendrier de jours fériés (type opaque côté C).
pub struct FeriaCalendar {
    cal: HolidayCalendar,
}

/// Écrit un statut dans un pointeur non nul.
///
/// # Safety
///
/// `out` doit être nul ou pointer vers un `i32` inscriptible.
unsafe fn write_status(out: *mut i32, status: FeriaStatus) {
    if !out.is_null() {
        // SAFETY : `out` est non nul et aligné (contrat de l'appelant C).
        unsafe { out.write(status as i32) };
    }
}

fn parse_date(year: i32, month: u8, day: u8) -> Result<Date, FeriaStatus> {
    Date::from_ymd(year, month, day).map_err(|e| match e {
        feria::DateError::YearOutOfRange(_) => FeriaStatus::DateOutOfRange,
        feria::DateError::InvalidMonth(_) | feria::DateError::InvalidDay { .. } => {
            FeriaStatus::InvalidDate
        }
    })
}

/// Exécute `f` en interceptant toute panique ; écrit `FERIA_PANIC` dans
/// `out_status` le cas échéant.
fn guard<F: FnOnce() -> FeriaStatus>(out_status: *mut i32, f: F) -> i32 {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(status) => {
            // SAFETY : `out_status` est fourni par l'appelant C (nul accepté).
            unsafe { write_status(out_status, status) };
            status as i32
        }
        Err(_) => {
            // SAFETY : idem.
            unsafe { write_status(out_status, FeriaStatus::Panic) };
            FeriaStatus::Panic as i32
        }
    }
}

/// Crée un calendrier pour un pays (`0` France, `1` Allemagne, `2` États-Unis,
/// `3` Royaume-Uni, `4` Espagne, `5` Italie, `6` Belgique).
///
/// Retourne `NULL` en cas d'erreur (code dans `out_status`, qui peut être
/// `NULL`). L'objet doit être libéré avec [`feria_calendar_free`].
///
/// # Safety
///
/// `out_status` doit être nul ou pointer vers un `i32` inscriptible.
#[no_mangle]
pub unsafe extern "C" fn feria_calendar_new(
    country: u32,
    out_status: *mut i32,
) -> *mut FeriaCalendar {
    let result = catch_unwind(AssertUnwindSafe(|| {
        match FeriaCountry::from_code(country) {
            Some(c) => {
                let cal = Box::new(FeriaCalendar {
                    cal: HolidayCalendar::for_country(c),
                });
                (Box::into_raw(cal), FeriaStatus::Ok)
            }
            None => (ptr::null_mut(), FeriaStatus::UnknownCountry),
        }
    }));
    match result {
        Ok((ptr, status)) => {
            // SAFETY : `out_status` est nul ou inscriptible (contrat C).
            unsafe { write_status(out_status, status) };
            ptr
        }
        Err(_) => {
            // SAFETY : idem.
            unsafe { write_status(out_status, FeriaStatus::Panic) };
            ptr::null_mut()
        }
    }
}

/// Libère un calendrier créé par [`feria_calendar_new`].
///
/// `NULL` est accepté et ignoré.
///
/// # Safety
///
/// `cal` doit être nul ou un pointeur retourné par [`feria_calendar_new`] et
/// ne doit pas avoir déjà été libéré.
#[no_mangle]
pub unsafe extern "C" fn feria_calendar_free(cal: *mut FeriaCalendar) {
    if cal.is_null() {
        return;
    }
    // SAFETY : `cal` provient de `Box::into_raw` et n'est libéré qu'une fois.
    drop(unsafe { Box::from_raw(cal) });
}

/// Indique si la date `(year, month, day)` est un jour férié.
///
/// `out_is_holiday` reçoit `1` (férié) ou `0`.
///
/// # Safety
///
/// `cal` doit être un pointeur valide retourné par [`feria_calendar_new`] ;
/// `out_is_holiday` doit pointer vers un `i32` inscriptible.
#[no_mangle]
pub unsafe extern "C" fn feria_is_holiday(
    cal: *const FeriaCalendar,
    year: i32,
    month: u8,
    day: u8,
    out_is_holiday: *mut i32,
) -> i32 {
    if cal.is_null() || out_is_holiday.is_null() {
        return FeriaStatus::NullPointer as i32;
    }
    // SAFETY : `cal` est valide pendant l'appel (contrat C).
    let calendar = unsafe { &*cal };
    guard(ptr::null_mut(), || match parse_date(year, month, day) {
        Ok(date) => {
            // SAFETY : `out_is_holiday` est non nul et inscriptible.
            unsafe {
                out_is_holiday.write(i32::from(calendar.cal.is_holiday(date)));
            }
            FeriaStatus::Ok
        }
        Err(status) => status,
    })
}

/// Indique si la date `(year, month, day)` est un jour ouvré (ni week-end,
/// ni férié).
///
/// # Safety
///
/// `cal` doit être valide ; `out_is_business` doit pointer vers un `i32`
/// inscriptible.
#[no_mangle]
pub unsafe extern "C" fn feria_is_business_day(
    cal: *const FeriaCalendar,
    year: i32,
    month: u8,
    day: u8,
    out_is_business: *mut i32,
) -> i32 {
    if cal.is_null() || out_is_business.is_null() {
        return FeriaStatus::NullPointer as i32;
    }
    // SAFETY : `cal` est valide pendant l'appel.
    let calendar = unsafe { &*cal };
    guard(ptr::null_mut(), || match parse_date(year, month, day) {
        Ok(date) => {
            // SAFETY : pointeur de sortie non nul et inscriptible.
            unsafe {
                out_is_business.write(i32::from(calendar.cal.is_business_day(date)));
            }
            FeriaStatus::Ok
        }
        Err(status) => status,
    })
}

fn write_date(out_year: *mut i32, out_month: *mut u8, out_day: *mut u8, date: Date) {
    // SAFETY : les trois pointeurs ont été vérifiés non nuls par l'appelant.
    unsafe {
        out_year.write(date.year);
        out_month.write(date.month);
        out_day.write(date.day);
    }
}

/// Calcule le premier jour ouvré strictement postérieur à la date donnée.
///
/// # Safety
///
/// `cal` doit être valide ; les pointeurs de sortie doivent être non nuls et
/// inscriptibles.
#[no_mangle]
pub unsafe extern "C" fn feria_next_business_day(
    cal: *const FeriaCalendar,
    year: i32,
    month: u8,
    day: u8,
    out_year: *mut i32,
    out_month: *mut u8,
    out_day: *mut u8,
) -> i32 {
    if cal.is_null() || out_year.is_null() || out_month.is_null() || out_day.is_null() {
        return FeriaStatus::NullPointer as i32;
    }
    // SAFETY : `cal` est valide pendant l'appel.
    let calendar = unsafe { &*cal };
    guard(ptr::null_mut(), || match parse_date(year, month, day) {
        Ok(date) => {
            write_date(
                out_year,
                out_month,
                out_day,
                calendar.cal.next_business_day(date),
            );
            FeriaStatus::Ok
        }
        Err(status) => status,
    })
}

/// Calcule le dernier jour ouvré strictement antérieur à la date donnée.
///
/// # Safety
///
/// `cal` doit être valide ; les pointeurs de sortie doivent être non nuls et
/// inscriptibles.
#[no_mangle]
pub unsafe extern "C" fn feria_previous_business_day(
    cal: *const FeriaCalendar,
    year: i32,
    month: u8,
    day: u8,
    out_year: *mut i32,
    out_month: *mut u8,
    out_day: *mut u8,
) -> i32 {
    if cal.is_null() || out_year.is_null() || out_month.is_null() || out_day.is_null() {
        return FeriaStatus::NullPointer as i32;
    }
    // SAFETY : `cal` est valide pendant l'appel.
    let calendar = unsafe { &*cal };
    guard(ptr::null_mut(), || match parse_date(year, month, day) {
        Ok(date) => {
            write_date(
                out_year,
                out_month,
                out_day,
                calendar.cal.previous_business_day(date),
            );
            FeriaStatus::Ok
        }
        Err(status) => status,
    })
}

/// Ajoute `days` jours ouvrés à la date donnée (`days` peut être négatif).
///
/// # Safety
///
/// `cal` doit être valide ; les pointeurs de sortie doivent être non nuls et
/// inscriptibles.
#[no_mangle]
pub unsafe extern "C" fn feria_add_business_days(
    cal: *const FeriaCalendar,
    year: i32,
    month: u8,
    day: u8,
    days: i64,
    out_year: *mut i32,
    out_month: *mut u8,
    out_day: *mut u8,
) -> i32 {
    if cal.is_null() || out_year.is_null() || out_month.is_null() || out_day.is_null() {
        return FeriaStatus::NullPointer as i32;
    }
    // SAFETY : `cal` est valide pendant l'appel.
    let calendar = unsafe { &*cal };
    guard(ptr::null_mut(), || match parse_date(year, month, day) {
        Ok(date) => {
            write_date(
                out_year,
                out_month,
                out_day,
                calendar.cal.add_business_days(date, days),
            );
            FeriaStatus::Ok
        }
        Err(status) => status,
    })
}

/// Compte les jours ouvrés dans l'intervalle `(start, end]` (négatif si
/// `end < start`).
///
/// # Safety
///
/// `cal` doit être valide ; `out_days` doit pointer vers un `i64` inscriptible.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn feria_business_days_between(
    cal: *const FeriaCalendar,
    start_year: i32,
    start_month: u8,
    start_day: u8,
    end_year: i32,
    end_month: u8,
    end_day: u8,
    out_days: *mut i64,
) -> i32 {
    if cal.is_null() || out_days.is_null() {
        return FeriaStatus::NullPointer as i32;
    }
    // SAFETY : `cal` est valide pendant l'appel.
    let calendar = unsafe { &*cal };
    guard(ptr::null_mut(), || {
        let start = match parse_date(start_year, start_month, start_day) {
            Ok(d) => d,
            Err(s) => return s,
        };
        let end = match parse_date(end_year, end_month, end_day) {
            Ok(d) => d,
            Err(s) => return s,
        };
        // SAFETY : `out_days` est non nul et inscriptible.
        unsafe {
            out_days.write(calendar.cal.business_days_between(start, end));
        }
        FeriaStatus::Ok
    })
}

/// Nombre de jours fériés observés pour l'année `year`.
///
/// # Safety
///
/// `cal` doit être valide ; `out_count` doit pointer vers un `i32`
/// inscriptible.
#[no_mangle]
pub unsafe extern "C" fn feria_holiday_count(
    cal: *const FeriaCalendar,
    year: i32,
    out_count: *mut i32,
) -> i32 {
    if cal.is_null() || out_count.is_null() {
        return FeriaStatus::NullPointer as i32;
    }
    // SAFETY : `cal` est valide pendant l'appel.
    let calendar = unsafe { &*cal };
    guard(ptr::null_mut(), || {
        let count = calendar.cal.holidays(year).len();
        // SAFETY : `out_count` est non nul et inscriptible.
        unsafe { out_count.write(count as i32) };
        FeriaStatus::Ok
    })
}

/// Écrit le nom UTF-8 du `index`-ième jour férié de `year` (ordre
/// chronologique) dans `buffer`.
///
/// Convention `snprintf` : au plus `capacity - 1` octets sont écrits, suivis
/// d'un NUL ; la longueur totale (hors NUL) est toujours écrite dans
/// `out_len`. `buffer` peut être `NULL` si `capacity` vaut 0 (on obtient
/// alors seulement la longueur).
///
/// # Safety
///
/// `cal` doit être valide ; `buffer` doit être nul ou pointer vers
/// `capacity` octets inscriptibles ; `out_len` doit pointer vers un `usize`
/// inscriptible.
#[no_mangle]
pub unsafe extern "C" fn feria_holiday_name(
    cal: *const FeriaCalendar,
    year: i32,
    index: u32,
    buffer: *mut c_char,
    capacity: usize,
    out_len: *mut usize,
) -> i32 {
    if cal.is_null() || out_len.is_null() || (buffer.is_null() && capacity > 0) {
        return FeriaStatus::NullPointer as i32;
    }
    // SAFETY : `cal` est valide pendant l'appel.
    let calendar = unsafe { &*cal };
    guard(ptr::null_mut(), || {
        let holidays = calendar.cal.holidays(year);
        let Some(holiday) = holidays.get(index as usize) else {
            return FeriaStatus::IndexOutOfRange;
        };
        let bytes = holiday.name.as_bytes();
        // SAFETY : `out_len` est non nul et inscriptible.
        unsafe { out_len.write(bytes.len()) };
        if !buffer.is_null() && capacity > 0 {
            let copy_len = bytes.len().min(capacity - 1);
            // SAFETY : `buffer` dispose de `capacity` octets ; on écrit
            // `copy_len <= capacity - 1` octets puis le NUL terminal.
            unsafe {
                ptr::copy_nonoverlapping(bytes.as_ptr(), buffer.cast::<u8>(), copy_len);
                buffer.add(copy_len).write(0);
            }
        }
        FeriaStatus::Ok
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_pointers_are_rejected() {
        assert_eq!(
            unsafe { feria_is_holiday(ptr::null(), 2024, 1, 1, ptr::null_mut()) },
            FeriaStatus::NullPointer as i32
        );
        unsafe { feria_calendar_free(ptr::null_mut()) };
    }
}
