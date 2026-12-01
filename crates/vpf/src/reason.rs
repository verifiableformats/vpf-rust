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
    StartTime,
    StartMinutes,
    StartPaths,
    LimitsRepeats,
    LimitsMinutes,
    LimitsCost,
    LimitsMonth,
    StepId,
    StepDuplicate,
    StepDo,
    StepRun,
    StepPlan,
    StepAgent,
    StepOnFail,
    ProofMissing,
    ProofMisplaced,
    ProofCount,
    ProofAlgorithm,
    ProofAgent,
    ProofSameAgent,
    ProofFields,
    NeedPath,
    NeedAtLeast,
    NeedFiles,
    NeedHeadings,
    ReferenceUnknown,
    ReferenceNotBefore,
}

impl Reason {
    /// Every reason, in the order of the specification's table.
    pub const ALL: [Self; 31] = [
        Self::FileInvalid,
        Self::PlanWish,
        Self::PlanSteps,
        Self::StartDays,
        Self::StartTime,
        Self::StartMinutes,
        Self::StartPaths,
        Self::LimitsRepeats,
        Self::LimitsMinutes,
        Self::LimitsCost,
        Self::LimitsMonth,
        Self::StepId,
        Self::StepDuplicate,
        Self::StepDo,
        Self::StepRun,
        Self::StepPlan,
        Self::StepAgent,
        Self::StepOnFail,
        Self::ProofMissing,
        Self::ProofMisplaced,
        Self::ProofCount,
        Self::ProofAlgorithm,
        Self::ProofAgent,
        Self::ProofSameAgent,
        Self::ProofFields,
        Self::NeedPath,
        Self::NeedAtLeast,
        Self::NeedFiles,
        Self::NeedHeadings,
        Self::ReferenceUnknown,
        Self::ReferenceNotBefore,
    ];

    /// The reason's id, such as `proof.missing`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FileInvalid => "file.invalid",
            Self::PlanWish => "plan.wish",
            Self::PlanSteps => "plan.steps",
            Self::StartDays => "start.days",
            Self::StartTime => "start.time",
            Self::StartMinutes => "start.minutes",
            Self::StartPaths => "start.paths",
            Self::LimitsRepeats => "limits.repeats",
            Self::LimitsMinutes => "limits.minutes",
            Self::LimitsCost => "limits.cost",
            Self::LimitsMonth => "limits.month",
            Self::StepId => "step.id",
            Self::StepDuplicate => "step.duplicate",
            Self::StepDo => "step.do",
            Self::StepRun => "step.run",
            Self::StepPlan => "step.plan",
            Self::StepAgent => "step.agent",
            Self::StepOnFail => "step.on_fail",
            Self::ProofMissing => "proof.missing",
            Self::ProofMisplaced => "proof.misplaced",
            Self::ProofCount => "proof.count",
            Self::ProofAlgorithm => "proof.algorithm",
            Self::ProofAgent => "proof.agent",
            Self::ProofSameAgent => "proof.same_agent",
            Self::ProofFields => "proof.fields",
            Self::NeedPath => "need.path",
            Self::NeedAtLeast => "need.at_least",
            Self::NeedFiles => "need.files",
            Self::NeedHeadings => "need.headings",
            Self::ReferenceUnknown => "reference.unknown",
            Self::ReferenceNotBefore => "reference.not_before",
        }
    }

    /// The problem, in an English sentence.
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::FileInvalid => "The file is not a plan in VPF 1.",
            Self::PlanWish => "The plan does not say what the person wishes.",
            Self::PlanSteps => "The plan has no step, or more than 200.",
            Self::StartDays => "A schedule has no day.",
            Self::StartTime => "A schedule's time is not HH:MM from 00:00 to 23:59.",
            Self::StartMinutes => "A run every so many minutes is set to 0.",
            Self::StartPaths => "A start on files names no path.",
            Self::LimitsRepeats => "Repeats are not 1 to 100.",
            Self::LimitsMinutes => "The minutes of a run are not 1 to 10080.",
            Self::LimitsCost => "The cost of a run is not more than 0.",
            Self::LimitsMonth => "The cost of a month is not more than 0.",
            Self::StepId => "An id is not 1 to 24 small letters, digits or -, or is asked.",
            Self::StepDuplicate => "Two steps have the same id.",
            Self::StepDo => "A step does not say what to do.",
            Self::StepRun => "An algorithm has no command, or a step done by someone else has one.",
            Self::StepPlan => {
                "A step done by a plan names none, or a step done by someone else names one."
            }
            Self::StepAgent => "A step no agent does chooses an agent, a model or tools.",
            Self::StepOnFail => "A step that is not an algorithm has someone behind it.",
            Self::ProofMissing => "A step an agent does has no proof.",
            Self::ProofMisplaced => "A step a person or another plan does carries a proof.",
            Self::ProofCount => "A step has more than 8 proofs.",
            Self::ProofAlgorithm => {
                "A proof by an algorithm has neither a command nor needs, or has both."
            }
            Self::ProofAgent => "A proof by an agent does not say what to look for.",
            Self::ProofSameAgent => "The agent that does a step is the one that judges it.",
            Self::ProofFields => "A proof has a field of another kind of proof.",
            Self::NeedPath => "A need has no path, or its path is outside the folder.",
            Self::NeedAtLeast => "A need of files asks for at least 0.",
            Self::NeedFiles => "A need of names does not say which files.",
            Self::NeedHeadings => "A need of headings names no heading.",
            Self::ReferenceUnknown => "A text names something that is neither asked nor a step.",
            Self::ReferenceNotBefore => {
                "A text names its own step or a later one where it may not."
            }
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
