//! The reasons a checker gives, as the specification names them.

/// Why a plan may not run. Each reason is an id that does not change, so that any program can
/// say it in its reader's language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(missing_docs)]
pub enum Reason {
    FileInvalid,
    PlanWish,
    PlanSteps,
    StartDays,
    StartDates,
    StartTime,
    StartMinutes,
    StartPaths,
    StartFrom,
    StartUntil,
    LimitsRepeats,
    LimitsDeadline,
    LimitsCost,
    LimitsMonth,
    StepId,
    StepDuplicate,
    StepDo,
    StepRun,
    StepPlan,
    StepAgent,
    StepOnFail,
    StepPerson,
    StepAfter,
    StepDeadline,
    StepNotBefore,
    StepChoices,
    StepWhen,
    StepForEach,
    StepOneByOne,
    ProofMissing,
    ProofCount,
    ProofAlgorithm,
    ProofAgent,
    ProofSameAgent,
    ProofFields,
    ProofTools,
    ProofPerson,
    ProofBackTo,
    ProofWhen,
    NeedPath,
    NeedAtLeast,
    NeedFiles,
    NeedHeadings,
    ReferenceUnknown,
    ReferenceNotBefore,
    ReferenceNotWaited,
    ReferenceItem,
}

impl Reason {
    /// Every reason, in the order of the specification's table.
    pub const ALL: [Self; 47] = [
        Self::FileInvalid,
        Self::PlanWish,
        Self::PlanSteps,
        Self::StartDays,
        Self::StartDates,
        Self::StartTime,
        Self::StartMinutes,
        Self::StartPaths,
        Self::StartFrom,
        Self::StartUntil,
        Self::LimitsRepeats,
        Self::LimitsDeadline,
        Self::LimitsCost,
        Self::LimitsMonth,
        Self::StepId,
        Self::StepDuplicate,
        Self::StepDo,
        Self::StepRun,
        Self::StepPlan,
        Self::StepAgent,
        Self::StepOnFail,
        Self::StepPerson,
        Self::StepAfter,
        Self::StepDeadline,
        Self::StepNotBefore,
        Self::StepChoices,
        Self::StepWhen,
        Self::StepForEach,
        Self::StepOneByOne,
        Self::ProofMissing,
        Self::ProofCount,
        Self::ProofAlgorithm,
        Self::ProofAgent,
        Self::ProofSameAgent,
        Self::ProofFields,
        Self::ProofTools,
        Self::ProofPerson,
        Self::ProofBackTo,
        Self::ProofWhen,
        Self::NeedPath,
        Self::NeedAtLeast,
        Self::NeedFiles,
        Self::NeedHeadings,
        Self::ReferenceUnknown,
        Self::ReferenceNotBefore,
        Self::ReferenceNotWaited,
        Self::ReferenceItem,
    ];

    /// The reason's id, such as `proof.missing`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FileInvalid => "file.invalid",
            Self::PlanWish => "plan.wish",
            Self::PlanSteps => "plan.steps",
            Self::StartDays => "start.days",
            Self::StartDates => "start.dates",
            Self::StartTime => "start.time",
            Self::StartMinutes => "start.minutes",
            Self::StartPaths => "start.paths",
            Self::StartFrom => "start.from",
            Self::StartUntil => "start.until",
            Self::LimitsRepeats => "limits.repeats",
            Self::LimitsDeadline => "limits.deadline",
            Self::LimitsCost => "limits.cost",
            Self::LimitsMonth => "limits.month",
            Self::StepId => "step.id",
            Self::StepDuplicate => "step.duplicate",
            Self::StepDo => "step.do",
            Self::StepRun => "step.run",
            Self::StepPlan => "step.plan",
            Self::StepAgent => "step.agent",
            Self::StepOnFail => "step.on_fail",
            Self::StepPerson => "step.person",
            Self::StepAfter => "step.after",
            Self::StepDeadline => "step.deadline",
            Self::StepNotBefore => "step.not_before",
            Self::StepChoices => "step.choices",
            Self::StepWhen => "step.when",
            Self::StepForEach => "step.for_each",
            Self::StepOneByOne => "step.one_by_one",
            Self::ProofMissing => "proof.missing",
            Self::ProofCount => "proof.count",
            Self::ProofAlgorithm => "proof.algorithm",
            Self::ProofAgent => "proof.agent",
            Self::ProofSameAgent => "proof.same_agent",
            Self::ProofFields => "proof.fields",
            Self::ProofTools => "proof.tools",
            Self::ProofPerson => "proof.person",
            Self::ProofBackTo => "proof.back_to",
            Self::ProofWhen => "proof.when",
            Self::NeedPath => "need.path",
            Self::NeedAtLeast => "need.at_least",
            Self::NeedFiles => "need.files",
            Self::NeedHeadings => "need.headings",
            Self::ReferenceUnknown => "reference.unknown",
            Self::ReferenceNotBefore => "reference.not_before",
            Self::ReferenceNotWaited => "reference.not_waited",
            Self::ReferenceItem => "reference.item",
        }
    }

    /// The problem, in an English sentence.
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::FileInvalid => "The file is not a plan in VPF 1.1.",
            Self::PlanWish => "The plan does not say what the person wishes.",
            Self::PlanSteps => "The plan has no step, or more than 200.",
            Self::StartDays => "A schedule names no day of the week and no day of the month.",
            Self::StartDates => "A day of the month is not 1 to 31, or is named twice.",
            Self::StartTime => "A schedule's time is not HH:MM from 00:00 to 23:59.",
            Self::StartMinutes => "A run every so many minutes is set to 0.",
            Self::StartPaths => "A start on files names no path.",
            Self::StartFrom => "When runs may start from is not a date and time with its offset.",
            Self::StartUntil => {
                "When runs may start until is not a date and time with its offset, or is not after from."
            }
            Self::LimitsRepeats => "Repeats are not 1 to 100.",
            Self::LimitsDeadline => {
                "The deadline of a run is neither a date and time with its offset nor a duration above zero."
            }
            Self::LimitsCost => "The cost of a run is not more than 0.",
            Self::LimitsMonth => "The cost of a month is not more than 0.",
            Self::StepId => "An id is not 1 to 24 small letters, digits or -, or is asked or item.",
            Self::StepDuplicate => "Two steps have the same id.",
            Self::StepDo => "A step does not say what to do.",
            Self::StepRun => "An algorithm has no command, or a step done by someone else has one.",
            Self::StepPlan => {
                "A step done by a plan names none or asks it a blank text or an empty object, or a step done by someone else names one or says what it asks one."
            }
            Self::StepAgent => "A step no agent does chooses an agent, a model or tools.",
            Self::StepOnFail => "A step that is not an algorithm has someone behind it.",
            Self::StepPerson => {
                "A step that is not a person's names a person, or names a blank id, no id or an id twice."
            }
            Self::StepAfter => {
                "A step waits for a step that is not written before it, or names one twice."
            }
            Self::StepDeadline => {
                "A deadline is neither a date and time with its offset nor a duration above zero."
            }
            Self::StepNotBefore => {
                "When a step may start is neither a date and time with its offset nor a duration above zero, or is a date not before its deadline."
            }
            Self::StepChoices => "A step has fewer than 2 choices, a blank one, or one twice.",
            Self::StepWhen => {
                "A step is not for one answer of a step it waits for and that has that choice."
            }
            Self::StepForEach => "A step is done for each item of a step it does not wait for.",
            Self::StepOneByOne => "A step does its items one by one but is not done for each item.",
            Self::ProofMissing => {
                "A step an agent does has no proof, or only proofs for one answer of a choice."
            }
            Self::ProofCount => "A step has more than 8 proofs.",
            Self::ProofAlgorithm => {
                "A proof by an algorithm has neither a command nor needs, or has both."
            }
            Self::ProofAgent => "A proof by an agent does not say what to look for.",
            Self::ProofSameAgent => "The agent that does a step is the one that judges it.",
            Self::ProofFields => "A proof has a field of another kind of proof.",
            Self::ProofTools => {
                "The agent that proves is given a kind of tool other than read and internet."
            }
            Self::ProofPerson => "A proof by a person names a blank id, no id or an id twice.",
            Self::ProofBackTo => {
                "A proof sends work back to no step, to a step twice, to a step its step does not wait for or that cannot be undone, or from a step done for each item."
            }
            Self::ProofWhen => {
                "A proof is not for one answer of its own step or one it waits for, that has that choice."
            }
            Self::NeedPath => "A need has no path, or its path is outside the folder.",
            Self::NeedAtLeast => "A need of files asks for at least 0.",
            Self::NeedFiles => "A need of names does not say which files.",
            Self::NeedHeadings => "A need of headings names no heading.",
            Self::ReferenceUnknown => "A text names something that is neither asked nor a step.",
            Self::ReferenceNotBefore => {
                "A text names its own step or a later one where it may not."
            }
            Self::ReferenceNotWaited => {
                "A text names an earlier step that its step does not wait for."
            }
            Self::ReferenceItem => "A text names item in a step that is not done for each item.",
        }
    }
}

impl std::fmt::Display for Reason {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::Reason;

    #[test]
    fn ids_are_unique() {
        let ids: std::collections::BTreeSet<_> =
            Reason::ALL.iter().map(|reason| reason.as_str()).collect();
        assert_eq!(ids.len(), Reason::ALL.len());
    }
}
