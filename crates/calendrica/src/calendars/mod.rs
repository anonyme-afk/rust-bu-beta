//! Implémentations arithmétiques des calendriers.
//!
//! Chaque module expose les mêmes opérations :
//! - `to_julian_day(year, month, day) -> i64` (sans validation) ;
//! - `from_julian_day(jdn) -> (year, month, day)` (sans validation de plage) ;
//! - `is_leap_year(year) -> bool` ;
//! - `months_in_year(year) -> u8` ;
//! - `days_in_month(year, month) -> Option<u8>` ;
//! - `month_name(month) -> Option<&'static str>`.
//!
//! Les fonctions publiques validées se trouvent sur [`crate::Calendar`].

pub mod coptic;
pub mod ethiopic;
pub mod french_republican;
pub mod gregorian;
pub mod hebrew;
pub mod indian;
pub mod islamic;
pub mod iso_week;
pub mod julian;
pub mod persian;

/// Borne une valeur `i128` dans la plage `i32` (saturation).
#[inline]
pub(crate) fn clamp_i32(v: i128) -> i32 {
    v.clamp(i128::from(i32::MIN), i128::from(i32::MAX)) as i32
}

/// Convertit un numéro de mois (1-based) en index de tableau, ou `None`.
#[inline]
pub(crate) fn month_index(month: u8) -> Option<usize> {
    if month == 0 {
        None
    } else {
        Some(usize::from(month - 1))
    }
}
