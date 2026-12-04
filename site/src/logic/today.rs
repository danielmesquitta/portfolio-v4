//! Today's date, and the numbers the page computes from it: the copyright year
//! and the years of experience.
//!
//! `make build` reads the clock once, when it writes the pages. The browser
//! reuses that date (see `App`), so both show the same numbers, and a wrong
//! clock on the visitor's device changes nothing. The site is deployed again
//! on the first day of each month, so the date is never more than a month old.

use serde::{Deserialize, Serialize};

/// Daniel started to work as a developer in October 2020.
const CAREER_START_YEAR: u32 = 2020;
const CAREER_START_MONTH: u32 = 10;

/// The current month, in UTC.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Today {
    pub(crate) year: u32,
    /// 1 = January … 12 = December.
    pub(crate) month: u32,
}

impl Today {
    /// Reads the system clock. A clock set before 1970 gives January 1970, so
    /// the page still renders.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn now() -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};

        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since_epoch| since_epoch.as_secs());
        Self::from_unix_days(seconds / 86_400)
    }

    /// Reads the browser clock, because `SystemTime::now()` panics in
    /// WebAssembly. The browser only gets here when it cannot read the date
    /// in the page.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn now() -> Self {
        let date = leptos::web_sys::js_sys::Date::new_0();
        Self {
            year: date.get_utc_full_year(),
            month: date.get_utc_month() + 1,
        }
    }

    /// Converts days since 1970-01-01 to a year and a month (proleptic
    /// Gregorian calendar).
    ///
    /// From Howard Hinnant's `civil_from_days` algorithm, without the day.
    #[cfg(not(target_arch = "wasm32"))]
    fn from_unix_days(days: u64) -> Self {
        let z = days + 719_468;
        let era = z / 146_097;
        let day_of_era = z - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_index = (5 * day_of_year + 2) / 153; // 0 = March … 11 = February
        // January and February belong to the next calendar year in this scheme.
        let (year, month) = if month_index < 10 {
            (year_of_era + era * 400, month_index + 3)
        } else {
            (year_of_era + era * 400 + 1, month_index - 9)
        };
        Self {
            year: u32::try_from(year).unwrap_or(u32::MAX),
            month: u32::try_from(month).expect("a month is 1 to 12"),
        }
    }

    /// Whole years of work since October 2020. The number goes up on
    /// 1 October, and the page shows it as "6+".
    pub(crate) fn years_of_experience(self) -> u32 {
        let years = self.year.saturating_sub(CAREER_START_YEAR);
        if self.month < CAREER_START_MONTH {
            years.saturating_sub(1)
        } else {
            years
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn month(year: u32, month: u32) -> Today {
        Today { year, month }
    }

    #[test]
    fn from_unix_days_gives_the_year_and_the_month() {
        assert_eq!(Today::from_unix_days(0), month(1970, 1));
        // 2024-02-29 and 2024-03-01: a leap day and the day after.
        assert_eq!(Today::from_unix_days(19_782), month(2024, 2));
        assert_eq!(Today::from_unix_days(19_783), month(2024, 3));
        // 2026-12-31 and 2027-01-01: the year changes.
        assert_eq!(Today::from_unix_days(20_818), month(2026, 12));
        assert_eq!(Today::from_unix_days(20_819), month(2027, 1));
    }

    #[test]
    fn the_years_of_experience_go_up_in_october() {
        assert_eq!(month(2026, 12).years_of_experience(), 6);
        assert_eq!(month(2027, 9).years_of_experience(), 6);
        assert_eq!(month(2027, 10).years_of_experience(), 7);
    }

    #[test]
    fn the_years_of_experience_are_never_negative() {
        assert_eq!(month(2020, 9).years_of_experience(), 0);
        assert_eq!(month(1970, 1).years_of_experience(), 0);
    }
}
