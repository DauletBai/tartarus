//! Read-only replay of lifetime entitlements and a community's executive mandate.
use crate::domain::Amount;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use time::Date;

type Result<T> = std::result::Result<T, &'static str>;

fn day(value: &str) -> Result<Date> {
    let b = value.as_bytes();
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || b.iter()
            .enumerate()
            .any(|(i, c)| i != 4 && i != 7 && !c.is_ascii_digit())
    {
        return Err("expected YYYY-MM-DD");
    }
    let year = value[..4].parse().map_err(|_| "invalid year")?;
    let month: u8 = value[5..7].parse().map_err(|_| "invalid month")?;
    let n = value[8..].parse().map_err(|_| "invalid day")?;
    Date::from_calendar_date(year, month.try_into().map_err(|_| "invalid month")?, n)
        .map_err(|_| "invalid calendar day")
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Start {
    PregnancyRegistration,
    ExistingResident,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NeedsFrom {
    from: String,
    daily_units: Amount,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LifeRecord {
    person: String,
    start: Start,
    registered_on: String,
    mother: Option<String>,
    birth: Option<String>,
    majority_on: Option<String>,
    last_day: Option<String>,
    needs: Vec<NeedsFrom>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Entitlement<'a> {
    pub person: &'a str,
    pub payee: Option<&'a str>,
    pub phase: &'static str,
    pub daily_units: Amount,
}

impl LifeRecord {
    fn entitlement(&self, date: Date) -> Result<Option<Entitlement<'_>>> {
        let first = day(&self.registered_on)?;
        if self.needs.first().map(|n| n.from.as_str()) != Some(self.registered_on.as_str()) {
            return Err("coverage must start on the registration day");
        }
        let birth = self.birth.as_deref().map(day).transpose()?;
        let majority = self.majority_on.as_deref().map(day).transpose()?;
        if majority.is_some_and(|m| birth.is_none_or(|b| b >= m)) {
            return Err("majority must follow birth");
        }
        let end = self.last_day.as_deref().map(day).transpose()?;
        if end.is_some_and(|end| end < first || birth.is_some_and(|b| b > end))
            || matches!(self.start, Start::PregnancyRegistration)
                && birth.is_some_and(|b| b < first)
            || matches!(self.start, Start::ExistingResident) && birth.is_some_and(|b| b > first)
        {
            return Err("inconsistent life dates");
        }
        let mut previous = None;
        let mut due = None;
        for need in &self.needs {
            let from = day(&need.from)?;
            if previous.is_some_and(|prev| from <= prev) || end.is_some_and(|end| from > end) {
                return Err("need changes must follow one another within the life record");
            }
            if from <= date {
                due = Some(need.daily_units);
            }
            previous = Some(from);
        }
        if end.is_some_and(|end| date > end) {
            return Ok(None);
        }
        let prenatal =
            matches!(self.start, Start::PregnancyRegistration) && birth.is_none_or(|b| date < b);
        Ok(due.map(|daily_units| Entitlement {
            person: &self.person,
            payee: if prenatal || majority.is_some_and(|m| date < m) {
                self.mother.as_deref()
            } else if matches!(self.start, Start::PregnancyRegistration) && majority.is_none() {
                None
            } else {
                Some(&self.person)
            },
            daily_units,
            phase: if prenatal {
                "Prenatal provision"
            } else {
                "Resident provision"
            },
        }))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ballot {
    voter: String,
    candidate: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Interval {
    Month,
    Quarter,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Review {
    on: String,
    completed: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Contest {
    role: String,
    starts_on: String,
    interval: Interval,
    eligible_voters: Vec<String>,
    qualified_candidates: Vec<String>,
    ballots: Vec<Ballot>,
    target: u32,
    reviews: Vec<Review>,
}

fn roster(ids: &[String]) -> Result<BTreeSet<&str>> {
    let mut members = BTreeSet::new();
    if ids.is_empty()
        || ids
            .iter()
            .any(|id| id.trim().is_empty() || !members.insert(id.as_str()))
    {
        return Err("a roster needs distinct, nonempty identifiers");
    }
    Ok(members)
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Mandate<'a> {
    pub role: &'a str,
    pub holder: Option<&'a str>,
    pub status: &'static str,
}

impl Contest {
    fn result(&self, date: Date) -> Result<Mandate<'_>> {
        let start = day(&self.starts_on)?;
        if start.day() != 1 || self.role.trim().is_empty() || self.target == 0 {
            return Err("specify a role, positive target and first day of a calendar month");
        }
        let voters = roster(&self.eligible_voters)?;
        let candidates = roster(&self.qualified_candidates)?;
        let mut cast = BTreeSet::new();
        let mut totals = BTreeMap::new();
        for ballot in &self.ballots {
            if !voters.contains(ballot.voter.as_str())
                || !candidates.contains(ballot.candidate.as_str())
                || !cast.insert(&ballot.voter)
            {
                return Err("invalid or duplicate ballot");
            }
            *totals.entry(ballot.candidate.as_str()).or_insert(0usize) += 1;
        }
        let winner = totals
            .into_iter()
            .find(|(_, n)| *n > voters.len() / 2)
            .map(|(id, _)| id);
        let mut outcome = Mandate {
            role: &self.role,
            holder: winner,
            status: "Executing community mandate",
        };
        if date < start || winner.is_none() {
            outcome.holder = None;
            outcome.status = if date < start {
                "Competition pending"
            } else {
                "New competition required"
            };
        }
        let months = match self.interval {
            Interval::Month => 1,
            Interval::Quarter => 3,
        };
        let month_index = |d: Date| d.year() * 12 + i32::from(u8::from(d.month()));
        let mut periods_passed = 0;
        let mut failed = false;
        for (i, review) in self.reviews.iter().enumerate() {
            let on = day(&review.on)?;
            if on > date {
                continue;
            }
            let expected = (i as i64 + 1) * i64::from(months);
            if winner.is_none()
                || failed
                || on.day() != 1
                || i64::from(month_index(on) - month_index(start)) != expected
            {
                return Err("review requires an active mandate and its scheduled boundary");
            }
            failed = review.completed < self.target;
            periods_passed += 1;
            if failed {
                outcome.holder = None;
                outcome.status = "Mandate ended at review";
            }
        }
        if outcome.holder.is_some()
            && (month_index(date) - month_index(start)) / months > periods_passed
        {
            outcome.holder = None;
            outcome.status = "Review evidence missing; mandate expired";
        }
        Ok(outcome)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommunityStudy {
    residents: Vec<LifeRecord>,
    contest: Contest,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct DayReport<'a> {
    pub by_payee: BTreeMap<&'a str, i64>,
    pub entitlements: Vec<Entitlement<'a>>,
    pub mandate: std::result::Result<Mandate<'a>, &'static str>,
}

impl CommunityStudy {
    fn review(&self, date: Date) -> Result<Mandate<'_>> {
        let start = day(&self.contest.starts_on)?;
        let mut community = BTreeSet::new();
        for resident in &self.residents {
            if resident
                .entitlement(start)?
                .is_some_and(|claim| claim.phase == "Resident provision")
            {
                community.insert(resident.person.as_str());
            }
        }
        if self
            .contest
            .eligible_voters
            .iter()
            .chain(&self.contest.qualified_candidates)
            .any(|id| !community.contains(id.as_str()))
        {
            return Err("contest includes an unregistered participant");
        }
        let mut mandate = self.contest.result(date)?;
        if let Some(holder) = mandate.holder
            && let Some(person) = self.residents.iter().find(|r| r.person == holder)
            && person.entitlement(date)?.is_none()
        {
            mandate.holder = None;
            mandate.status = "Vacant; new competition required";
        }
        Ok(mandate)
    }

    pub fn on(&self, date: &str) -> Result<DayReport<'_>> {
        let date = day(date)?;
        let mut people = BTreeSet::new();
        let mut entitlements = Vec::new();
        for record in &self.residents {
            if record.person.trim().is_empty() || !people.insert(&record.person) {
                return Err("missing or duplicate person");
            }
            if let Some(due) = record.entitlement(date)? {
                entitlements.push(due);
            }
        }
        let active: BTreeSet<_> = entitlements
            .iter()
            .filter(|r| r.phase == "Resident provision")
            .map(|r| r.person)
            .collect();
        let mut by_payee = BTreeMap::<&str, i64>::new();
        for row in &entitlements {
            if let Some(payee) = row.payee {
                if !active.contains(payee) {
                    return Err("payee needs an active resident record");
                }
                let total = by_payee.entry(payee).or_default();
                *total = total
                    .checked_add(row.daily_units.units())
                    .ok_or("payee total overflow")?;
            }
        }
        Ok(DayReport {
            by_payee,
            entitlements,
            mandate: self.review(date),
        })
    }
}

pub const EXAMPLE: &str = include_str!("../fixtures/community-mandate.json");

#[cfg(test)]
mod tests {
    use super::*;
    fn study() -> CommunityStudy {
        serde_json::from_str(EXAMPLE).unwrap()
    }
    fn due(s: &CommunityStudy, date: &str, who: &str) -> Option<i64> {
        s.on(date)
            .unwrap()
            .entitlements
            .into_iter()
            .find(|row| row.person == who)
            .map(|r| r.daily_units.units())
    }
    #[test]
    fn prenatal_birth_and_last_day_are_inclusive_and_replayable() {
        let s = study();
        assert_eq!(due(&s, "2026-05-09", "Child"), None);
        assert_eq!(due(&s, "2026-05-10", "Child"), Some(30));
        assert_eq!(due(&s, "2026-12-31", "Child"), Some(30));
        let at_birth = s.on("2027-01-01").unwrap();
        assert_eq!(
            at_birth
                .entitlements
                .iter()
                .filter(|r| r.person == "Child")
                .count(),
            1
        );
        assert_eq!(due(&s, "2027-01-01", "Child"), Some(80));
        assert_eq!(due(&s, "2027-02-02", "Retired resident"), Some(140));
        assert_eq!(due(&s, "2027-02-03", "Retired resident"), None);
        assert_eq!(study().on("2027-01-01").unwrap(), at_birth);
    }
    #[test]
    fn the_mother_receives_each_child_entitlement_until_majority() {
        let s = study();
        for (date, total) in [
            ("2026-05-09", 120),
            ("2026-05-10", 150),
            ("2026-12-31", 150),
            ("2027-01-01", 200),
            ("2044-12-31", 200),
        ] {
            let report = s.on(date).unwrap();
            assert_eq!(report.by_payee["Mother"], total);
            assert!(!report.by_payee.contains_key("Child"));
        }
        let report = s.on("2045-01-01").unwrap();
        assert_eq!(report.by_payee["Mother"], 120);
        assert_eq!(report.by_payee["Child"], 80);
        let mut legacy = study();
        legacy.residents[1].mother = None;
        let pending = legacy.on("2026-05-10").unwrap();
        assert_eq!(pending.by_payee["Mother"], 120);
        assert!(
            pending
                .entitlements
                .iter()
                .any(|row| row.payee.is_none() && row.daily_units.units() == 30)
        );
    }
    #[test]
    fn office_can_expire_without_affecting_anyones_provision() {
        let mut s = study();
        assert_eq!(
            s.on("2027-01-31").unwrap().mandate.unwrap().holder,
            Some("Coordinator")
        );
        let failed = s.on("2027-02-01").unwrap();
        assert_eq!(failed.mandate.unwrap().holder, None);
        let same_day = serde_json::to_value(failed.entitlements).unwrap();
        s.contest.reviews[1].completed = 10;
        let passed = s.on("2027-02-01").unwrap();
        assert_eq!(passed.mandate.unwrap().holder, Some("Coordinator"));
        assert_eq!(serde_json::to_value(passed.entitlements).unwrap(), same_day);
        s.contest.reviews.clear();
        assert_eq!(
            s.on("2027-01-01").unwrap().mandate.unwrap().status,
            "Review evidence missing; mandate expired"
        );
    }
    #[test]
    fn quarter_crosses_year_boundary_and_counts_each_vote_once() {
        let mut s = study();
        s.contest.interval = Interval::Quarter;
        s.contest.reviews.clear();
        assert_eq!(
            s.on("2027-02-28").unwrap().mandate.unwrap().holder,
            Some("Coordinator")
        );
        assert_eq!(s.on("2027-03-01").unwrap().mandate.unwrap().holder, None);
        s.contest.ballots.pop();
        assert_eq!(s.on("2026-12-01").unwrap().mandate.unwrap().holder, None);
        s.contest.ballots[1].voter = s.contest.ballots[0].voter.clone();
        let invalid = s.on("2026-12-01").unwrap();
        assert!(invalid.mandate.is_err());
        assert_eq!(invalid.entitlements.len(), 4);
    }
    #[test]
    fn rejects_impossible_dates_and_duplicate_entitlements() {
        let mut s = study();
        assert!(s.on("2027-02-29").is_err());
        s.residents[1].last_day = Some("2026-06-10".into());
        assert!(s.on("2026-06-05").is_err());
        let mut s = study();
        s.residents[1].registered_on = "2026-05-09".into();
        assert!(s.on("2026-05-09").is_err());
        let mut s = study();
        s.residents.push(study().residents.remove(0));
        assert!(s.on("2027-02-01").is_err());
    }
}
