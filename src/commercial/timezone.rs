// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! IANA timezones from the tz database compiled into the binary, converting
//! to and from the `chrono` types the rest of the crate uses.

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use jiff::tz::{AmbiguousOffset, Offset, TimeZone, TimeZoneDatabase};
use std::sync::OnceLock;

fn database() -> &'static TimeZoneDatabase {
    static DB: OnceLock<TimeZoneDatabase> = OnceLock::new();
    DB.get_or_init(TimeZoneDatabase::bundled)
}

#[derive(Debug, Clone)]
pub struct Zone(TimeZone);

impl Zone {
    /// Looks up an IANA name. The match is exact: jiff itself ignores case,
    /// but stored contracts must carry the canonical spelling.
    pub fn parse(name: &str) -> Option<Self> {
        let zone = database().get(name).ok()?;
        (zone.iana_name() == Some(name) && name != "Etc/Unknown").then_some(Self(zone))
    }

    /// The calendar date in this zone at instant `t`.
    pub fn local_date(&self, t: DateTime<Utc>) -> Option<NaiveDate> {
        let offset = self
            .0
            .to_offset(jiff::Timestamp::from_second(t.timestamp()).ok()?);
        t.naive_utc()
            .checked_add_signed(chrono::Duration::seconds(offset.seconds().into()))
            .map(|local| local.date())
    }

    /// The instant a local wall time refers to: the earlier one when the time
    /// occurs twice, `None` when it is skipped by a transition.
    pub fn earliest_instant(&self, local: NaiveDateTime) -> Option<DateTime<Utc>> {
        use chrono::{Datelike, Timelike};
        let civil = jiff::civil::DateTime::new(
            i16::try_from(local.year()).ok()?,
            i8::try_from(local.month()).ok()?,
            i8::try_from(local.day()).ok()?,
            i8::try_from(local.hour()).ok()?,
            i8::try_from(local.minute()).ok()?,
            i8::try_from(local.second()).ok()?,
            0,
        )
        .ok()?;
        let offset: Offset = match self.0.to_ambiguous_timestamp(civil).offset() {
            AmbiguousOffset::Unambiguous { offset } => offset,
            AmbiguousOffset::Fold { before, .. } => before,
            AmbiguousOffset::Gap { .. } => return None,
        };
        local
            .checked_sub_signed(chrono::Duration::seconds(offset.seconds().into()))
            .map(|utc| utc.and_utc())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    fn utc(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    #[test]
    fn names_are_matched_exactly() {
        assert!(Zone::parse("Europe/Berlin").is_some());
        assert!(Zone::parse("UTC").is_some());
        for bad in [
            "europe/berlin",
            "utc",
            "Berlin",
            "Etc/Unknown",
            "",
            "+02:00",
        ] {
            assert!(Zone::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn repeated_and_skipped_wall_times() {
        let ny = Zone::parse("America/New_York").unwrap();
        // 01:30 happens twice on 2026-11-01; the EDT one comes first.
        assert_eq!(
            ny.earliest_instant(local("2026-11-01 01:30")),
            Some(utc("2026-11-01T05:30:00Z"))
        );
        // 02:30 does not exist on 2026-03-08.
        assert_eq!(ny.earliest_instant(local("2026-03-08 02:30")), None);
    }

    #[test]
    fn local_date_crosses_midnight() {
        let akl = Zone::parse("Pacific/Auckland").unwrap();
        assert_eq!(
            akl.local_date(utc("2026-01-09T23:00:00Z")),
            NaiveDate::from_ymd_opt(2026, 1, 10)
        );
    }
}
