//! Read, check and show plans in the Verifiable Plan Format (VPF).
//!
//! A plan says what is wanted, who does each step and what proves each step is done. This
//! crate reads a plan from its JSON text, tells every problem the specification defines, and
//! says the plan in words a person can read before it runs.
//!
//! ```
//! let text = r#"{
//!   "$schema": "vpf/1.1",
//!   "wish": "Say hello",
//!   "steps": [{ "id": "hello", "do": "Say hello.", "by": "person" }]
//! }"#;
//! let report = vpf::check(text);
//! assert!(report.problems.is_empty());
//! let plan = report.plan.expect("a plan that may run");
//! assert_eq!(plan.steps[0].id, "hello");
//! ```
//!
//! The specification is at <https://verifiableplanformat.org/specification/v1/>.

mod check;
mod plan;
mod reason;
mod shape;
mod words;

pub use check::{Problem, Report, check, check_plan};
pub use plan::{
    Asked, By, Day, Ids, Limits, Need, OnFail, Plan, Proof, Proofs, Prover, SCHEMA, Start, Starts,
    Step, Tool,
};
pub use reason::Reason;
pub use words::{ProofWords, StepWords, deadline_words, words, words_text};
