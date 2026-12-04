//! The problems of a plan, as section 6 of the specification lists them.

use std::collections::{BTreeMap, BTreeSet};

use crate::plan::{Asked, By, Ids, Need, Plan, Proof, Prover, Start, Step, Tool};
use crate::reason::Reason;
use crate::shape::shape;

/// The longest id.
const ID_LENGTH: usize = 24;
/// The most steps of one plan.
const MOST_STEPS: usize = 200;
/// The most proofs of one step.
const MOST_PROOFS: usize = 8;

/// Something wrong with a plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// The step it is about, when it is about one.
    pub step: Option<String>,
    /// Why, as an id that does not change.
    pub reason: Reason,
    /// More about it, when there is more to say.
    pub detail: Option<String>,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let about = self.step.as_deref().unwrap_or("the whole plan");
        write!(
            formatter,
            "{}: {about}: {}",
            self.reason,
            self.reason.sentence()
        )?;
        if let Some(detail) = &self.detail {
            write!(formatter, " ({detail})")?;
        }
        Ok(())
    }
}

/// What a check found.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    /// Every problem. None when the plan may run.
    pub problems: Vec<Problem>,
    /// The plan, when the file is one.
    pub plan: Option<Plan>,
}

impl Report {
    /// Whether the plan may run.
    pub fn may_run(&self) -> bool {
        self.problems.is_empty() && self.plan.is_some()
    }
}

/// Checks a plan given as JSON text.
///
/// A file that is not a plan has one problem, [`Reason::FileInvalid`]. A plan is then checked
/// for its own problems, and only a plan with none is checked for what its texts name.
pub fn check(text: &str) -> Report {
    let invalid = |detail: String| Report {
        problems: vec![Problem {
            step: None,
            reason: Reason::FileInvalid,
            detail: Some(detail),
        }],
        plan: None,
    };
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => return invalid(format!("not JSON: {error}")),
    };
    let wrong = shape(&value);
    if !wrong.is_empty() {
        return invalid(wrong.join("; "));
    }
    match serde_json::from_value::<Plan>(value) {
        Ok(plan) => Report {
            problems: check_plan(&plan),
            plan: Some(plan),
        },
        Err(error) => invalid(error.to_string()),
    }
}

/// The problems of a plan already read.
pub fn check_plan(plan: &Plan) -> Vec<Problem> {
    let mut found = Found::default();
    own(plan, &mut found);
    if found.problems.is_empty() {
        references(plan, &mut found);
    }
    found.problems
}

#[derive(Default)]
struct Found {
    problems: Vec<Problem>,
}

impl Found {
    fn add(&mut self, step: Option<&str>, reason: Reason, detail: Option<String>) {
        let step = step.map(str::to_owned);
        if !self
            .problems
            .iter()
            .any(|problem| problem.step == step && problem.reason == reason)
        {
            self.problems.push(Problem {
                step,
                reason,
                detail,
            });
        }
    }

    fn plan(&mut self, reason: Reason) {
        self.add(None, reason, None);
    }
}

fn blank(text: Option<&str>) -> bool {
    text.is_none_or(|text| text.trim().is_empty())
}

fn valid_time(time: &str) -> bool {
    let bytes = time.as_bytes();
    bytes.len() == 5
        && bytes[2] == b':'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, byte)| i == 2 || byte.is_ascii_digit())
        && (u32::from(bytes[0] - b'0') * 10 + u32::from(bytes[1] - b'0')) < 24
        && bytes[3] < b'6'
}

fn valid_id(id: &str) -> bool {
    (1..=ID_LENGTH).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && id != "asked"
        && id != "item"
}

/// Digits, then the unit, at the start of a text: the digits and what follows the unit.
fn number_then(text: &str, unit: u8) -> Option<(&str, &str)> {
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    (digits > 0 && text.as_bytes().get(digits) == Some(&unit))
        .then(|| (&text[..digits], &text[digits + 1..]))
}

/// Whether a text is a duration above zero: `P` and weeks, or days and a time of hours, minutes
/// and seconds, in whole numbers.
fn is_duration(text: &str) -> bool {
    let Some(rest) = text.strip_prefix('P') else {
        return false;
    };
    let mut numbers = Vec::new();
    if let Some((weeks, "")) = number_then(rest, b'W') {
        numbers.push(weeks);
    } else {
        let mut rest = rest;
        if let Some((days, after)) = number_then(rest, b'D') {
            numbers.push(days);
            rest = after;
        }
        if let Some(time) = rest.strip_prefix('T') {
            if time.is_empty() {
                return false;
            }
            rest = time;
            for unit in *b"HMS" {
                if let Some((number, after)) = number_then(rest, unit) {
                    numbers.push(number);
                    rest = after;
                }
            }
        }
        if !rest.is_empty() {
            return false;
        }
    }
    numbers
        .iter()
        .any(|number| number.bytes().any(|digit| digit != b'0'))
}

/// Whether a text is a date and time with its offset, such as `2027-01-15T18:00:00-03:00`.
fn is_date_time(text: &str) -> bool {
    let bytes = text.as_bytes();
    let digits = |from: usize, count: usize| -> Option<u32> {
        let part = bytes.get(from..from + count)?;
        part.iter().all(u8::is_ascii_digit).then(|| {
            part.iter()
                .fold(0, |sum, digit| sum * 10 + u32::from(digit - b'0'))
        })
    };
    let at = |place: usize, byte: u8| bytes.get(place) == Some(&byte);
    let (Some(year), Some(month), Some(day), Some(hour), Some(minute)) = (
        digits(0, 4),
        digits(5, 2),
        digits(8, 2),
        digits(11, 2),
        digits(14, 2),
    ) else {
        return false;
    };
    if !(at(4, b'-') && at(7, b'-') && at(10, b'T') && at(13, b':')) {
        return false;
    }
    let mut place = 16;
    let mut second = 0;
    if at(place, b':') {
        let Some(seconds) = digits(place + 1, 2) else {
            return false;
        };
        second = seconds;
        place += 3;
        if at(place, b'.') {
            let fraction = bytes[place + 1..]
                .iter()
                .take_while(|byte| byte.is_ascii_digit())
                .count();
            if fraction == 0 {
                return false;
            }
            place += 1 + fraction;
        }
    }
    let offset = match bytes.get(place) {
        Some(b'Z') if place + 1 == bytes.len() => Some((0, 0)),
        Some(b'+' | b'-') if place + 6 == bytes.len() && at(place + 3, b':') => {
            digits(place + 1, 2).zip(digits(place + 4, 2))
        }
        _ => None,
    };
    let Some((offset_hour, offset_minute)) = offset else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    (1..=12).contains(&month)
        && (1..=days).contains(&day)
        && hour <= 23
        && minute <= 59
        && second <= 59
        && offset_hour <= 23
        && offset_minute <= 59
}

/// Whether a text is a deadline: a date and time with its offset, or a duration above zero.
pub(crate) fn is_deadline(text: &str) -> bool {
    is_duration(text) || is_date_time(text)
}

/// The moment a date and time names, in seconds since 1970 in UTC, or nothing for another text.
fn instant(text: &str) -> Option<i64> {
    if !is_date_time(text) {
        return None;
    }
    let number = |from: usize, to: usize| text.get(from..to)?.parse::<i64>().ok();
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute) = (number(11, 13)?, number(14, 16)?);
    let second = if text.as_bytes().get(16) == Some(&b':') {
        number(17, 19)?
    } else {
        0
    };
    let offset = if text.ends_with('Z') {
        0
    } else {
        let at = text.len() - 6;
        let sign = if text.as_bytes()[at] == b'-' { -1 } else { 1 };
        sign * (number(at + 1, at + 3)? * 3600 + number(at + 4, at + 6)? * 60)
    };
    // Days from 1970-01-01 to this date, in the proleptic Gregorian calendar.
    let shifted = if month <= 2 { year - 1 } else { year };
    let era = shifted.div_euclid(400);
    let of_era = shifted - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let of_era_days = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    let days = era * 146_097 + of_era_days - 719_468;
    Some(days * 86_400 + hour * 3600 + minute * 60 + second - offset)
}

/// For each step, the places of the steps it waits for: those its `after` names, or the step
/// written before it, and every step those wait for in turn. A name that is not an earlier step
/// is left out.
pub(crate) fn waited_for(steps: &[Step]) -> Vec<BTreeSet<usize>> {
    let mut waited: Vec<BTreeSet<usize>> = Vec::with_capacity(steps.len());
    for (n, step) in steps.iter().enumerate() {
        let direct: Vec<usize> = match &step.after {
            Some(after) => after
                .iter()
                .filter_map(|name| steps[..n].iter().position(|earlier| &earlier.id == name))
                .collect(),
            None => n.checked_sub(1).into_iter().collect(),
        };
        let mut all = BTreeSet::new();
        for at in direct {
            all.insert(at);
            all.extend(waited[at].iter().copied());
        }
        waited.push(all);
    }
    waited
}

/// Whether ids name one person or more, none blank and none twice.
fn good_ids(ids: &Ids) -> bool {
    let list = ids.list();
    let distinct: BTreeSet<&String> = list.iter().collect();
    !list.is_empty() && !list.iter().any(|id| blank(Some(id))) && distinct.len() == list.len()
}

/// Whether a path stays inside the folder.
fn inside(path: &str) -> bool {
    if path.trim().is_empty() || path.starts_with('/') || path.starts_with('\\') {
        return false;
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return false;
    }
    !path.split(['/', '\\']).any(|part| part == "..")
}

fn own(plan: &Plan, found: &mut Found) {
    if blank(Some(&plan.wish)) {
        found.plan(Reason::PlanWish);
    }
    if plan.steps.is_empty() || plan.steps.len() > MOST_STEPS {
        found.plan(Reason::PlanSteps);
    }
    match plan.start() {
        Start::Schedule { days, dates, time } => {
            if days.is_empty() && dates.is_empty() {
                found.plan(Reason::StartDays);
            }
            let named: BTreeSet<i64> = dates.iter().copied().collect();
            if dates.iter().any(|date| !(1..=31).contains(date)) || named.len() != dates.len() {
                found.plan(Reason::StartDates);
            }
            if !valid_time(&time) {
                found.plan(Reason::StartTime);
            }
        }
        Start::Every { minutes: 0 } => found.plan(Reason::StartMinutes),
        Start::Files { paths } if paths.iter().all(|path| blank(Some(path))) => {
            found.plan(Reason::StartPaths);
        }
        _ => {}
    }
    let from = plan.runs_from();
    if from.is_some_and(|from| !is_date_time(from)) {
        found.plan(Reason::StartFrom);
    }
    if let Some(until) = plan.runs_until() {
        let before = from.and_then(instant).zip(instant(until));
        if !is_date_time(until) || before.is_some_and(|(from, until)| until <= from) {
            found.plan(Reason::StartUntil);
        }
    }
    if let Some(limits) = &plan.limits {
        if limits
            .repeats
            .is_some_and(|repeats| !(1..=100).contains(&repeats))
        {
            found.plan(Reason::LimitsRepeats);
        }
        if limits
            .deadline
            .as_deref()
            .is_some_and(|deadline| !is_deadline(deadline))
        {
            found.plan(Reason::LimitsDeadline);
        }
        if limits.cost.is_some_and(|cost| cost <= 0.0) {
            found.plan(Reason::LimitsCost);
        }
        if limits.month.is_some_and(|month| month <= 0.0) {
            found.plan(Reason::LimitsMonth);
        }
    }
    let waited = waited_for(&plan.steps);
    let mut seen = BTreeSet::new();
    for (n, step) in plan.steps.iter().enumerate() {
        let name = if step.id.is_empty() {
            format!("#{}", n + 1)
        } else {
            step.id.clone()
        };
        if !valid_id(&step.id) {
            found.add(Some(&name), Reason::StepId, None);
        }
        if !seen.insert(step.id.as_str()) {
            found.add(Some(&name), Reason::StepDuplicate, None);
        }
        step_problems(step, &name, found);
        order_problems(plan, n, &waited[n], &name, found);
    }
}

/// The problems of when a step is done: whom it waits for, its deadline, its choices, the answer
/// it is for and the items it is done for.
fn order_problems(plan: &Plan, n: usize, waited: &BTreeSet<usize>, name: &str, found: &mut Found) {
    let at = Some(name);
    let step = &plan.steps[n];
    let place = |id: &str| plan.steps.iter().position(|step| step.id == id);
    if let Some(after) = &step.after {
        let earlier = &plan.steps[..n];
        let distinct: BTreeSet<&String> = after.iter().collect();
        if after
            .iter()
            .any(|name| !earlier.iter().any(|step| &step.id == name))
            || distinct.len() != after.len()
        {
            found.add(at, Reason::StepAfter, None);
        }
    }
    if step
        .deadline
        .as_deref()
        .is_some_and(|deadline| !is_deadline(deadline))
    {
        found.add(at, Reason::StepDeadline, None);
    }
    if let Some(soonest) = step.not_before.as_deref() {
        let late = instant(soonest)
            .zip(step.deadline.as_deref().and_then(instant))
            .is_some_and(|(soonest, deadline)| soonest >= deadline);
        if !is_deadline(soonest) || late {
            found.add(at, Reason::StepNotBefore, None);
        }
    }
    if let Some(choices) = &step.choices {
        let distinct: BTreeSet<&String> = choices.iter().collect();
        if choices.len() < 2
            || choices.iter().any(|choice| blank(Some(choice)))
            || distinct.len() != choices.len()
        {
            found.add(at, Reason::StepChoices, None);
        }
    }
    // Whether `when` is one answer of a step this step waits for, or of this step for a proof, that has that choice.
    let for_one_answer = |when: &BTreeMap<String, String>, own: bool| {
        when.len() == 1
            && when.iter().all(|(id, answer)| {
                place(id).is_some_and(|asked| {
                    (waited.contains(&asked) || own && asked == n)
                        && plan.steps[asked]
                            .choices
                            .as_ref()
                            .is_some_and(|choices| choices.contains(answer))
                })
            })
    };
    if step
        .when
        .as_ref()
        .is_some_and(|when| !for_one_answer(when, false))
    {
        found.add(at, Reason::StepWhen, None);
    }
    for when in step.proofs().iter().filter_map(|proof| proof.when.as_ref()) {
        if !for_one_answer(when, true) {
            found.add(at, Reason::ProofWhen, None);
        }
    }
    for back in step
        .proofs()
        .iter()
        .filter_map(|proof| proof.back_to.as_ref())
    {
        let distinct: BTreeSet<&String> = back.iter().collect();
        let waits = back.iter().all(|id| {
            place(id).is_some_and(|earlier| {
                waited.contains(&earlier) && !plan.steps[earlier].irreversible()
            })
        });
        if back.is_empty() || distinct.len() != back.len() || !waits || step.for_each.is_some() {
            found.add(at, Reason::ProofBackTo, None);
        }
    }
    if step.one_by_one.is_some() && step.for_each.is_none() {
        found.add(at, Reason::StepOneByOne, None);
    }
    if let Some(for_each) = &step.for_each {
        if !place(for_each).is_some_and(|items| waited.contains(&items)) {
            found.add(at, Reason::StepForEach, None);
        }
    }
}

fn step_problems(step: &Step, name: &str, found: &mut Found) {
    let at = Some(name);
    if blank(Some(&step.what)) {
        found.add(at, Reason::StepDo, None);
    }
    if if step.by == By::Algorithm {
        blank(step.run.as_deref())
    } else {
        step.run.is_some()
    } {
        found.add(at, Reason::StepRun, None);
    }
    if if step.by == By::Plan {
        blank(step.plan.as_deref()) || step.asked.as_ref().is_some_and(Asked::is_blank)
    } else {
        step.plan.is_some() || step.asked.is_some()
    } {
        found.add(at, Reason::StepPlan, None);
    }
    if step.by != By::Agent
        && (step.agent.is_some() || step.model.is_some() || step.tools.is_some())
    {
        found.add(at, Reason::StepAgent, None);
    }
    if step.on_fail.is_some() && step.by != By::Algorithm {
        found.add(at, Reason::StepOnFail, None);
    }
    if step
        .person
        .as_ref()
        .is_some_and(|person| step.by != By::Person || !good_ids(person))
    {
        found.add(at, Reason::StepPerson, None);
    }
    let proofs = step.proofs();
    if step.by == By::Agent && proofs.iter().all(|proof| proof.when.is_some()) {
        found.add(at, Reason::ProofMissing, None);
    }
    if proofs.len() > MOST_PROOFS {
        found.add(at, Reason::ProofCount, None);
    }
    for proof in proofs {
        proof_problems(step, proof, at, found);
    }
}

/// The problems of one proof of a step.
fn proof_problems(step: &Step, proof: &Proof, at: Option<&str>, found: &mut Found) {
    let strays = match proof.by {
        Prover::Algorithm => {
            proof.check.is_some()
                || proof.agent.is_some()
                || proof.model.is_some()
                || proof.tools.is_some()
                || proof.ask.is_some()
                || proof.person.is_some()
        }
        Prover::Agent => {
            proof.run.is_some()
                || proof.needs.is_some()
                || proof.ask.is_some()
                || proof.person.is_some()
        }
        Prover::Person => {
            proof.run.is_some()
                || proof.needs.is_some()
                || proof.check.is_some()
                || proof.agent.is_some()
                || proof.model.is_some()
                || proof.tools.is_some()
        }
    };
    if strays {
        found.add(at, Reason::ProofFields, None);
    }
    match proof.by {
        Prover::Algorithm => {
            let by_command = proof.run.is_some();
            let by_needs = !proof.needs().is_empty();
            if by_command == by_needs || (by_command && blank(proof.run.as_deref())) {
                found.add(at, Reason::ProofAlgorithm, None);
            }
            for need in proof.needs() {
                need_problems(need, at, found);
            }
        }
        Prover::Agent => {
            if blank(proof.check.as_deref()) {
                found.add(at, Reason::ProofAgent, None);
            }
            if proof.agent.is_some() && proof.agent == step.agent {
                found.add(at, Reason::ProofSameAgent, None);
            }
            if proof.tools.as_ref().is_some_and(|tools| {
                tools
                    .iter()
                    .any(|tool| !matches!(tool, Tool::Read | Tool::Internet))
            }) {
                found.add(at, Reason::ProofTools, None);
            }
        }
        Prover::Person => {
            if proof
                .person
                .as_ref()
                .is_some_and(|person| !good_ids(person))
            {
                found.add(at, Reason::ProofPerson, None);
            }
        }
    }
}

fn need_problems(need: &Need, at: Option<&str>, found: &mut Found) {
    if !inside(need.path()) {
        found.add(at, Reason::NeedPath, Some(need.path().to_owned()));
    }
    match need {
        Need::Files {
            at_least: Some(0), ..
        } => found.add(at, Reason::NeedAtLeast, None),
        Need::Names { files, .. } if blank(Some(files)) => found.add(at, Reason::NeedFiles, None),
        Need::Headings { headings, .. }
            if headings.is_empty() || headings.iter().any(|h| blank(Some(h))) =>
        {
            found.add(at, Reason::NeedHeadings, None);
        }
        _ => {}
    }
}

/// The names a text refers to, such as `report` in `{{ report }}`.
pub(crate) fn names(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find("{{") {
        rest = &rest[open + 2..];
        let Some(close) = rest.find("}}") else { break };
        let inner = rest[..close].trim();
        if !inner.is_empty() && !inner.contains(char::is_whitespace) && !inner.contains(['{', '}'])
        {
            out.push(inner);
        }
        rest = &rest[close + 2..];
    }
    out
}

/// The ids of who does a step or a proof, each as a text that may hold references.
fn ids_of(ids: Option<&Ids>) -> impl Iterator<Item = Option<&str>> {
    ids.map(Ids::list)
        .unwrap_or_default()
        .iter()
        .map(|id| Some(id.as_str()))
}

fn references(plan: &Plan, found: &mut Found) {
    let ids: Vec<&str> = plan.steps.iter().map(|step| step.id.as_str()).collect();
    let waited = waited_for(&plan.steps);
    for (n, step) in plan.steps.iter().enumerate() {
        let mut work = vec![
            Some(step.what.as_str()),
            step.run.as_deref(),
            step.agent.as_deref(),
        ];
        work.extend(step.asked.iter().flat_map(Asked::texts).map(Some));
        work.extend(ids_of(step.person.as_ref()));
        let mut proofs = Vec::new();
        for proof in step.proofs() {
            proofs.extend([
                proof.run.as_deref(),
                proof.check.as_deref(),
                proof.ask.as_deref(),
                proof.agent.as_deref(),
            ]);
            proofs.extend(ids_of(proof.person.as_ref()));
            proofs.extend(proof.needs().iter().map(|need| Some(need.path())));
        }
        // A proof comes after the work it proves, so it may also name its own step's answer.
        let texts = work
            .into_iter()
            .map(|text| (text, false))
            .chain(proofs.into_iter().map(|text| (text, true)));
        for (text, in_proof) in texts {
            for name in text.map(names).unwrap_or_default() {
                let shown = Some(format!("{{{{{name}}}}}"));
                let mut parts = name.split('.');
                let base = parts.next().unwrap_or_default();
                if parts.any(str::is_empty) {
                    found.add(Some(&step.id), Reason::ReferenceUnknown, shown);
                    continue;
                }
                if base == "asked" {
                    continue;
                }
                if base == "item" {
                    if step.for_each.is_none() {
                        found.add(Some(&step.id), Reason::ReferenceItem, shown);
                    }
                    continue;
                }
                let reason = match ids.iter().position(|id| *id == base) {
                    None => Some(Reason::ReferenceUnknown),
                    Some(at) if waited[n].contains(&at) || (in_proof && at == n) => None,
                    Some(at) if at >= n => Some(Reason::ReferenceNotBefore),
                    Some(_) => Some(Reason::ReferenceNotWaited),
                };
                if let Some(reason) = reason {
                    found.add(Some(&step.id), reason, shown);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{inside, instant, is_deadline, names, valid_time};

    #[test]
    fn dates_are_compared_as_moments_whatever_their_offset() {
        assert_eq!(instant("1970-01-01T00:00Z"), Some(0));
        assert_eq!(
            instant("2027-03-10T00:00-03:00"),
            instant("2027-03-10T03:00:00Z")
        );
        assert!(instant("2024-02-29T23:59:59+01:00") < instant("2024-03-01T00:00Z"));
        assert_eq!(instant("P7D"), None);
    }

    #[test]
    fn deadlines_are_dates_with_offsets_or_durations_above_zero() {
        for good in [
            "P7D",
            "P2W",
            "PT45M",
            "P1DT12H",
            "PT0H30M",
            "2027-01-15T18:00-03:00",
            "2027-01-15T18:00:00Z",
            "2028-02-29T09:30:15.250+05:30",
        ] {
            assert!(is_deadline(good), "{good}");
        }
        for bad in [
            "",
            "P",
            "PT",
            "P1DT",
            "P0D",
            "PT0S",
            "P1M",
            "P1Y",
            "P1W2D",
            "P1.5D",
            "7 days",
            "2027-01-15",
            "2027-01-15T18:00",
            "2027-02-29T09:00Z",
            "2027-13-01T09:00Z",
            "2027-01-15T24:00Z",
            "2027-01-15t18:00z",
            "2027-01-15T18:00:00.Z",
        ] {
            assert!(!is_deadline(bad), "{bad}");
        }
    }

    #[test]
    fn names_are_read_with_spaces_and_without() {
        assert_eq!(
            names("from {{numbers}} and {{ asked }}, not {{two words}} or {{}}"),
            ["numbers", "asked"]
        );
    }

    #[test]
    fn times_are_hours_and_minutes() {
        assert!(valid_time("00:00") && valid_time("23:59") && valid_time("08:30"));
        assert!(
            !valid_time("24:00")
                && !valid_time("8:30")
                && !valid_time("12:60")
                && !valid_time("8am")
        );
    }

    #[test]
    fn paths_stay_inside_the_folder() {
        assert!(inside("report/report.md") && inside("./a") && inside("a..b/c"));
        assert!(
            !inside("")
                && !inside("/etc")
                && !inside("\\x")
                && !inside("C:x")
                && !inside("a/../../b")
        );
    }
}
