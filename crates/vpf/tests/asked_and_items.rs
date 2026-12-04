//! A plan's step may ask with named texts, and a step may do its items one after the other.

use std::collections::BTreeMap;

use serde_json::json;
use vpf::{Asked, Plan};

const PLAN: &str = r#"{
  "$schema": "vpf/1.1",
  "wish": "Every round built",
  "steps": [
    { "id": "pieces", "do": "List the pieces, one per line.", "by": "algorithm", "run": "cat pieces.txt" },
    { "id": "rounds", "do": "Build the round {{item}}.", "by": "plan", "plan": "round", "for_each": "pieces",
      "one_by_one": true, "asked": { "piece": "{{item}}", "branch": "v3", "attempts": 2, "files": ["notes/{{item}}.md"] } }
  ]
}"#;

#[test]
fn a_plan_s_step_asks_with_named_texts() {
    let plan: Plan = serde_json::from_str(PLAN).expect("a plan");
    let fields = BTreeMap::from([
        ("attempts".to_owned(), json!(2)),
        ("branch".to_owned(), json!("v3")),
        ("files".to_owned(), json!(["notes/{{item}}.md"])),
        ("piece".to_owned(), json!("{{item}}")),
    ]);
    assert_eq!(plan.steps[1].asked, Some(Asked::Fields(fields)));
    assert_eq!(
        plan.steps[1].asked.as_ref().map(Asked::texts),
        Some(vec!["v3", "notes/{{item}}.md", "{{item}}"])
    );
}

#[test]
fn a_step_does_its_items_one_after_the_other() {
    let plan: Plan = serde_json::from_str(PLAN).expect("a plan");
    assert!(plan.steps[1].one_by_one());
    assert!(!plan.steps[0].one_by_one());
}

#[test]
fn a_plan_with_named_texts_has_no_problem_and_is_said_in_words() {
    let report = vpf::check(PLAN);
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    let words = vpf::words_text(&report.plan.expect("a plan"));
    assert!(
        words.contains(
            "asked “attempts: 2, branch: v3, files: [\"notes/{{item}}.md\"], piece: {{item}}”"
        ),
        "{words}"
    );
    assert!(words.contains("one after the other"), "{words}");
}
