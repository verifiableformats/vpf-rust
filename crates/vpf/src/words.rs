//! A plan as a person reads it: for each step, what to do, who does it and what proves it.

use std::fmt::Write as _;

use crate::plan::{Asked, By, OnFail, Plan, Proof, Prover, Step, Tool};

/// One step, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepWords {
    /// The step's place, from 1.
    pub number: usize,
    /// The step's id.
    pub id: String,
    /// What to do.
    pub what: String,
    /// The answers it may give, when it offers choices.
    pub choices: Vec<String>,
    /// When it starts and whether it runs, one sentence each. Empty when it simply follows the
    /// step before it.
    pub when: Vec<String>,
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

const UNITS: [(u8, &str); 5] = [
    (b'W', "week"),
    (b'D', "day"),
    (b'H', "hour"),
    (b'M', "minute"),
    (b'S', "second"),
];

/// Words in a list: "ana", "ana and bruno", "ana, bruno and carla".
fn listed<S: AsRef<str>>(words: &[S]) -> String {
    joined(words, "and")
}

/// Words in a list, the last one joined by this word: "ana, bruno or carla".
fn joined<S: AsRef<str>>(words: &[S], last_with: &str) -> String {
    match words {
        [] => String::new(),
        [one] => one.as_ref().to_owned(),
        [first @ .., last] => {
            let first: Vec<&str> = first.iter().map(AsRef::as_ref).collect();
            format!("{} {last_with} {}", first.join(", "), last.as_ref())
        }
    }
}

/// A deadline, in words: "within 7 days", or "by 2027-01-15 18:00 (-03:00)".
pub fn deadline_words(text: &str) -> String {
    let before = if text.starts_with('P') {
        "within"
    } else {
        "by"
    };
    format!("{before} {}", time_words(text))
}

/// The soonest a step may start, in words: "Not before 7 days after slab.", or
/// "Not before 2027-03-10 08:00 (-03:00).". `waits` are the steps it waits for first, as written.
fn not_before_words<S: AsRef<str>>(text: &str, waits: &[S]) -> String {
    if !text.starts_with('P') {
        return format!("Not before {}.", time_words(text));
    }
    let from = if waits.is_empty() {
        "the run starts".to_owned()
    } else {
        listed(waits)
    };
    format!("Not before {} after {from}.", time_words(text))
}

/// A duration in words, "7 days", or a date and time, "2027-01-15 18:00 (-03:00)".
fn time_words(text: &str) -> String {
    if let Some(duration) = text.strip_prefix('P') {
        let mut parts = Vec::new();
        let mut digits = String::new();
        for byte in duration.bytes().filter(|byte| *byte != b'T') {
            if byte.is_ascii_digit() {
                digits.push(char::from(byte));
                continue;
            }
            let number: u64 = digits.parse().unwrap_or_default();
            digits.clear();
            if let Some((_, unit)) = UNITS.iter().find(|(letter, _)| *letter == byte) {
                if number > 0 {
                    let plural = if number == 1 { "" } else { "s" };
                    parts.push(format!("{number} {unit}{plural}"));
                }
            }
        }
        return listed(&parts);
    }
    let (date, time) = text.split_once('T').unwrap_or((text, ""));
    let zone = if time.ends_with('Z') {
        "UTC"
    } else {
        time.get(time.len().saturating_sub(6)..).unwrap_or_default()
    };
    format!("{date} {} ({zone})", time.get(..5).unwrap_or(time))
}

/// When a step starts and whether it runs, in words.
fn when_words(step: &Step, waits: &[String]) -> Vec<String> {
    let mut said = Vec::new();
    if let Some(after) = &step.after {
        said.push(if after.is_empty() {
            "At the start of the run, beside the other steps.".to_owned()
        } else {
            format!("After {}.", listed(after))
        });
    }
    for (id, answer) in step.when.iter().flatten() {
        said.push(format!("Only when {id} answers “{answer}”."));
    }
    if let Some(items) = step
        .for_each
        .as_deref()
        .filter(|items| !items.trim().is_empty())
    {
        let together = if step.one_by_one() {
            "one after the other"
        } else {
            "all at the same time"
        };
        said.push(format!("Once for each item of {items}, {together}."));
    }
    if let Some(soonest) = step.not_before.as_deref().filter(|d| !d.trim().is_empty()) {
        said.push(not_before_words(soonest, waits));
    }
    if let Some(deadline) = step.deadline.as_deref().filter(|d| !d.trim().is_empty()) {
        said.push(format!("It must be done {}.", deadline_words(deadline)));
    }
    if step.irreversible() {
        said.push(
            "It cannot be undone: the person who asked approves before it starts.".to_owned(),
        );
    }
    said
}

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
        Prover::Agent => {
            let web = proof
                .tools
                .as_ref()
                .is_some_and(|tools| tools.contains(&Tool::Internet));
            let says = if web {
                "Another agent, which may read the web, must find this true:"
            } else {
                "Another agent must find this true:"
            };
            words(says, None, proof.check.clone())
        }
        Prover::Person => {
            let who = proof.person.as_ref().map_or_else(
                || "The person who asked".to_owned(),
                // Any one of a group answers for all.
                |person| joined(person.list(), "or"),
            );
            match &proof.ask {
                Some(ask) if !ask.trim().is_empty() => {
                    words(&format!("{who} answers yes to:"), None, Some(ask.clone()))
                }
                _ => words(&format!("{who} approves."), None, None),
            }
        }
    }
}

/// The proofs of a step in words, each followed by the path it is asked on and where its refusal may send the work.
fn proofs_words(step: &Step) -> Vec<ProofWords> {
    let mut proofs: Vec<ProofWords> = Vec::new();
    for proof in step.proofs() {
        proofs.push(proof_words(proof));
        for (id, answer) in proof.when.iter().flatten() {
            proofs.push(ProofWords {
                says: format!("Only when {id} answers “{answer}”."),
                code: None,
                quote: None,
            });
        }
        if let Some(back) = proof.back_to.as_ref().filter(|back| !back.is_empty()) {
            proofs.push(ProofWords {
                says: format!(
                    "If it refuses, the work may go back to {}.",
                    joined(back, "or")
                ),
                code: None,
                quote: None,
            });
        }
    }
    proofs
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
                By::Person => match &step.person {
                    None => "The person who asked".to_owned(),
                    Some(person) => {
                        let together = if person.list().len() > 1 {
                            ", together"
                        } else {
                            ""
                        };
                        format!("{}{together}", listed(person.list()))
                    }
                },
                By::Plan => {
                    let asked = match &step.asked {
                        Some(Asked::Text(text)) if !text.trim().is_empty() => {
                            format!(", asked “{text}”")
                        }
                        Some(Asked::Fields(fields)) => {
                            let said: Vec<String> = fields
                                .iter()
                                .map(|(name, value)| match value {
                                    serde_json::Value::String(text) => format!("{name}: {text}"),
                                    other => format!("{name}: {other}"),
                                })
                                .collect();
                            format!(", asked “{}”", said.join(", "))
                        }
                        _ => String::new(),
                    };
                    format!(
                        "Another plan: `{}`{asked}",
                        step.plan.as_deref().unwrap_or_default()
                    )
                }
            };
            let mut proofs = proofs_words(step);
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
                choices: step.choices.clone().unwrap_or_default(),
                when: when_words(
                    step,
                    step.after.as_deref().unwrap_or(match n.checked_sub(1) {
                        Some(before) => std::slice::from_ref(&plan.steps[before].id),
                        None => &[],
                    }),
                ),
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
            "\nStep {} · {}\n  What to do:     {}\n",
            step.number, step.id, step.what
        );
        if !step.choices.is_empty() {
            let _ = writeln!(text, "  Answers one of: {}", step.choices.join(", "));
        }
        for (i, when) in step.when.iter().enumerate() {
            let label = if i == 0 { "When:" } else { "" };
            let _ = writeln!(text, "  {label:<15} {when}");
        }
        let _ = writeln!(text, "  Who does it:    {}", step.who);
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
          "$schema": "vpf/1.1",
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
                  The person who asked answers yes to: “Send it?”

Step 3 · send
  What to do:     Send it.
  Who does it:    The person who asked
  What proves it: Their word stands.
";
        assert_eq!(words_text(&plan), expected);
    }

    #[test]
    fn people_order_choices_and_items_read_in_words() {
        let text = r#"{
          "$schema": "vpf/1.1",
          "wish": "A new hire",
          "steps": [
            { "id": "kind", "do": "Choose the contract.", "by": "person", "person": "finance",
              "choices": ["employment", "agreement"], "deadline": "P1DT12H" },
            { "id": "candidates", "do": "List them.", "by": "algorithm", "run": "list", "after": [] },
            { "id": "interviews", "do": "Interview {{item}}.", "by": "person",
              "person": ["ana", "bruno", "carla"], "after": ["kind", "candidates"],
              "when": { "kind": "employment" }, "for_each": "candidates",
              "deadline": "2027-01-15T18:00:00-03:00",
              "proof": { "by": "person", "person": ["ana", "bruno"], "ask": "Done?" } }
          ]
        }"#;
        let report = crate::check(text);
        assert!(report.problems.is_empty(), "{:?}", report.problems);
        let expected = "The wish: A new hire

Step 1 · kind
  What to do:     Choose the contract.
  Answers one of: employment, agreement
  When:           It must be done within 1 day and 12 hours.
  Who does it:    finance
  What proves it: Their word stands.

Step 2 · candidates
  What to do:     List them.
  When:           At the start of the run, beside the other steps.
  Who does it:    An algorithm runs `list`
  What proves it: The command ends without an error.

Step 3 · interviews
  What to do:     Interview {{item}}.
  When:           After kind and candidates.
                  Only when kind answers “employment”.
                  Once for each item of candidates, all at the same time.
                  It must be done by 2027-01-15 18:00 (-03:00).
  Who does it:    ana, bruno and carla, together
  What proves it: ana or bruno answers yes to: “Done?”
";
        assert_eq!(words_text(&report.plan.expect("a plan")), expected);
    }

    #[test]
    fn a_step_that_waits_says_from_when() {
        let text = r#"{
          "$schema": "vpf/1.1",
          "wish": "A wall",
          "steps": [
            { "id": "slab", "do": "Pour the slab.", "by": "person" },
            { "id": "walls", "do": "Raise the walls.", "by": "person", "not_before": "P7D", "deadline": "P15D" },
            { "id": "roof", "do": "Put on the roof.", "by": "person", "after": [], "not_before": "PT2H" },
            { "id": "paint", "do": "Paint.", "by": "person", "not_before": "2027-04-01T07:00-03:00" }
          ]
        }"#;
        let report = crate::check(text);
        assert!(report.problems.is_empty(), "{:?}", report.problems);
        let shown = words_text(&report.plan.expect("a plan"));
        for line in [
            "  When:           Not before 7 days after slab.\n                  It must be done within 15 days.\n",
            "  When:           At the start of the run, beside the other steps.\n                  Not before 2 hours after the run starts.\n",
            "  When:           Not before 2027-04-01 07:00 (-03:00).\n",
        ] {
            assert!(shown.contains(line), "{line}\n{shown}");
        }
    }

    #[test]
    fn a_proof_that_sends_work_back_says_where() {
        let text = r#"{
          "$schema": "vpf/1.1",
          "wish": "A report",
          "steps": [
            { "id": "a", "do": "Write a.md.", "by": "person", "after": [] },
            { "id": "b", "do": "Write b.md.", "by": "person", "after": [] },
            { "id": "c", "do": "Write c.md.", "by": "person", "after": [] },
            { "id": "report", "do": "Join the parts in report.md.", "by": "algorithm", "run": "cat a.md b.md > report.md",
              "after": ["a", "b"], "proof": { "by": "person", "person": "editor", "ask": "Right?", "back_to": ["a", "b"] } }
          ]
        }"#;
        let report = crate::check(text);
        assert!(report.problems.is_empty(), "{:?}", report.problems);
        let plan = report.plan.expect("a plan");
        assert!(words_text(&plan).ends_with(
            "Step 4 · report
  What to do:     Join the parts in report.md.
  When:           After a and b.
  Who does it:    An algorithm runs `cat a.md b.md > report.md`
  What proves it: editor answers yes to: “Right?”
                  If it refuses, the work may go back to a or b.
"
        ));
    }

    #[test]
    fn what_a_plan_is_asked_and_a_judge_that_reads_the_web_are_said() {
        let text = r#"{
          "$schema": "vpf/1.1",
          "wish": "A new colleague with accounts",
          "steps": [
            { "id": "pick", "do": "Name the one to hire.", "by": "person" },
            { "id": "accounts", "do": "Open the accounts of {{pick}}.", "by": "plan", "plan": "onboarding", "asked": "{{pick}}" },
            { "id": "brief", "do": "Write brief.md.", "by": "agent",
              "proof": { "by": "agent", "check": "Its sources say it.", "tools": ["read", "internet"] } }
          ]
        }"#;
        let report = crate::check(text);
        assert!(report.problems.is_empty(), "{:?}", report.problems);
        let shown = words_text(&report.plan.expect("a plan"));
        for line in [
            "  Who does it:    Another plan: `onboarding`, asked “{{pick}}”\n",
            "  What proves it: Another agent, which may read the web, must find this true: “Its sources say it.”\n",
        ] {
            assert!(shown.contains(line), "{line}\n{shown}");
        }
    }

    #[test]
    fn a_proof_for_one_path_and_work_that_cannot_be_undone_are_said() {
        let text = r#"{
          "$schema": "vpf/1.1",
          "wish": "A release",
          "steps": [
            { "id": "design", "do": "Answer mac or cloud.", "by": "person", "choices": ["mac", "cloud"] },
            { "id": "build", "do": "Build it.", "by": "agent",
              "proof": [ { "by": "algorithm", "run": "make test" },
                         { "by": "person", "ask": "Works on the Mac?", "when": { "design": "mac" } } ] },
            { "id": "push", "do": "Push the tag.", "by": "algorithm", "run": "git push", "irreversible": true }
          ]
        }"#;
        let report = crate::check(text);
        assert!(report.problems.is_empty(), "{:?}", report.problems);
        let shown = words_text(&report.plan.expect("a plan"));
        for line in [
            "                  The person who asked answers yes to: “Works on the Mac?”\n                  Only when design answers “mac”.\n",
            "  When:           It cannot be undone: the person who asked approves before it starts.\n",
        ] {
            assert!(shown.contains(line), "{line}\n{shown}");
        }
    }
}
