//! A plan as a person reads it: for each step, what to do, who does it and what proves it.

use std::fmt::Write as _;

use crate::plan::{By, OnFail, Plan, Proof, Prover};

/// One step, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepWords {
    /// The step's place, from 1.
    pub number: usize,
    /// The step's id.
    pub id: String,
    /// What to do.
    pub what: String,
    /// Who does it, such as "An algorithm runs `make test`".
    pub who: String,
    /// What proves it, one line per proof.
    pub proofs: Vec<ProofWords>,
}

/// One proof, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofWords {
    /// What must happen, such as "A command must pass:".
    pub says: String,
    /// The command or the paths, when there are.
    pub code: Option<String>,
    /// What an agent must find true, or what the person is asked.
    pub quote: Option<String>,
}

impl std::fmt::Display for ProofWords {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.says)?;
        if let Some(code) = &self.code {
            write!(formatter, " `{code}`")?;
        }
        if let Some(quote) = &self.quote {
            write!(formatter, " “{quote}”")?;
        }
        Ok(())
    }
}

const BEHIND: &str = "If the command fails, an agent fixes what stands in the way, and the command runs again as the proof.";

fn proof_words(proof: &Proof) -> ProofWords {
    let words = |says: &str, code: Option<String>, quote: Option<String>| ProofWords {
        says: says.to_owned(),
        code,
        quote,
    };
    match proof.by {
        Prover::Algorithm => {
            if let Some(run) = &proof.run {
                words("A command must pass:", Some(run.clone()), None)
            } else {
                let paths: Vec<&str> = proof.needs().iter().map(crate::plan::Need::path).collect();
                words("These must be there:", Some(paths.join(", ")), None)
            }
        }
        Prover::Agent => words(
            "Another agent must find this true:",
            None,
            proof.check.clone(),
        ),
        Prover::Person => match &proof.ask {
            Some(ask) if !ask.trim().is_empty() => {
                words("The person answers yes to:", None, Some(ask.clone()))
            }
            _ => words("The person approves.", None, None),
        },
    }
}

/// The steps of a plan, in words.
pub fn words(plan: &Plan) -> Vec<StepWords> {
    plan.steps
        .iter()
        .enumerate()
        .map(|(n, step)| {
            let who = match step.by {
                By::Agent => "An agent".to_owned(),
                By::Algorithm => format!(
                    "An algorithm runs `{}`",
                    step.run.as_deref().unwrap_or_default()
                ),
                By::Person => "A person".to_owned(),
                By::Plan => format!(
                    "Another plan: `{}`",
                    step.plan.as_deref().unwrap_or_default()
                ),
            };
            let mut proofs: Vec<ProofWords> = step.proofs().iter().map(proof_words).collect();
            if proofs.is_empty() {
                let none = match step.by {
                    By::Person => "Their word stands.",
                    By::Algorithm => "The command ends without an error.",
                    By::Plan => "The other plan's own proofs.",
                    By::Agent => "Nothing yet.",
                };
                proofs.push(ProofWords {
                    says: none.to_owned(),
                    code: None,
                    quote: None,
                });
            }
            if step.on_fail == Some(OnFail::Agent) {
                proofs.push(ProofWords {
                    says: BEHIND.to_owned(),
                    code: None,
                    quote: None,
                });
            }
            StepWords {
                number: n + 1,
                id: step.id.clone(),
                what: step.what.clone(),
                who,
                proofs,
            }
        })
        .collect()
}

/// The plan in words, as plain text.
pub fn words_text(plan: &Plan) -> String {
    let mut text = format!("The wish: {}\n", plan.wish);
    for step in words(plan) {
        let _ = write!(
            text,
            "\nStep {} · {}\n  What to do:     {}\n  Who does it:    {}\n",
            step.number, step.id, step.what, step.who
        );
        for (i, proof) in step.proofs.iter().enumerate() {
            let label = if i == 0 { "What proves it:" } else { "" };
            let _ = writeln!(text, "  {label:<15} {proof}");
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::words_text;

    #[test]
    fn a_plan_reads_in_words() {
        let text = r#"{
          "$schema": "vpf/1",
          "wish": "The report, sent",
          "steps": [
            { "id": "numbers", "do": "Export the sales.", "by": "algorithm", "run": "export", "on_fail": "agent" },
            { "id": "report", "do": "Write the report.", "by": "agent",
              "proof": [{ "by": "algorithm", "needs": [{ "need": "files", "path": "report.md" }] },
                        { "by": "person", "ask": "Send it?" }] },
            { "id": "send", "do": "Send it.", "by": "person" }
          ]
        }"#;
        let plan = crate::check(text).plan.expect("a plan");
        let expected = "The wish: The report, sent

Step 1 · numbers
  What to do:     Export the sales.
  Who does it:    An algorithm runs `export`
  What proves it: The command ends without an error.
                  If the command fails, an agent fixes what stands in the way, and the command runs again as the proof.

Step 2 · report
  What to do:     Write the report.
  Who does it:    An agent
  What proves it: These must be there: `report.md`
                  The person answers yes to: “Send it?”

Step 3 · send
  What to do:     Send it.
  Who does it:    A person
  What proves it: Their word stands.
";
        assert_eq!(words_text(&plan), expected);
    }
}
