//! The problems of a plan, as section 6 of the specification lists them.

use std::collections::BTreeSet;

use crate::plan::{By, Need, Plan, Prover, Start, Step};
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
        Start::Schedule { days, time } => {
            if days.is_empty() {
                found.plan(Reason::StartDays);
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
    if let Some(limits) = &plan.limits {
        if limits
            .repeats
            .is_some_and(|repeats| !(1..=100).contains(&repeats))
        {
            found.plan(Reason::LimitsRepeats);
        }
        if limits
            .minutes
            .is_some_and(|minutes| !(1..=10_080).contains(&minutes))
        {
            found.plan(Reason::LimitsMinutes);
        }
        if limits.cost.is_some_and(|cost| cost <= 0.0) {
            found.plan(Reason::LimitsCost);
        }
        if limits.month.is_some_and(|month| month <= 0.0) {
            found.plan(Reason::LimitsMonth);
        }
    }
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
        blank(step.plan.as_deref())
    } else {
        step.plan.is_some()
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
    let proofs = step.proofs();
    if step.by == By::Agent && proofs.is_empty() {
        found.add(at, Reason::ProofMissing, None);
    }
    if matches!(step.by, By::Person | By::Plan) && !proofs.is_empty() {
        found.add(at, Reason::ProofMisplaced, None);
    }
    if proofs.len() > MOST_PROOFS {
        found.add(at, Reason::ProofCount, None);
    }
    for proof in proofs {
        let strays = match proof.by {
            Prover::Algorithm => {
                proof.check.is_some()
                    || proof.agent.is_some()
                    || proof.model.is_some()
                    || proof.ask.is_some()
            }
            Prover::Agent => proof.run.is_some() || proof.needs.is_some() || proof.ask.is_some(),
            Prover::Person => {
                proof.run.is_some()
                    || proof.needs.is_some()
                    || proof.check.is_some()
                    || proof.agent.is_some()
                    || proof.model.is_some()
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
            }
            Prover::Person => {}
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

fn references(plan: &Plan, found: &mut Found) {
    let ids: Vec<&str> = plan.steps.iter().map(|step| step.id.as_str()).collect();
    for (n, step) in plan.steps.iter().enumerate() {
        let work = [Some(step.what.as_str()), step.run.as_deref()];
        let mut proofs = Vec::new();
        for proof in step.proofs() {
            proofs.extend([
                proof.run.as_deref(),
                proof.check.as_deref(),
                proof.ask.as_deref(),
            ]);
            proofs.extend(proof.needs().iter().map(|need| Some(need.path())));
        }
        // A proof is asked after the work it proves, so it may also name its own step.
        let texts = work
            .into_iter()
            .map(|text| (text, n))
            .chain(proofs.into_iter().map(|text| (text, n + 1)));
        for (text, before) in texts {
            for name in text.map(names).unwrap_or_default() {
                if name == "asked" {
                    continue;
                }
                match ids.iter().position(|id| *id == name) {
                    None => found.add(
                        Some(&step.id),
                        Reason::ReferenceUnknown,
                        Some(format!("{{{{{name}}}}}")),
                    ),
                    Some(at) if at >= before => {
                        found.add(
                            Some(&step.id),
                            Reason::ReferenceNotBefore,
                            Some(format!("{{{{{name}}}}}")),
                        );
                    }
                    Some(_) => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{inside, names, valid_time};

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
