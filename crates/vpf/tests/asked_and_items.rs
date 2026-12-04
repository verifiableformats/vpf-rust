//! A plan's step may ask with named texts, and a step may do its items one after the other.

use std::collections::BTreeMap;

use vpf::{Asked, Plan};

const PLAN: &str = r#"{
  "$schema": "vpf/1.1",
  "wish": "Every round built",
  "steps": [
    { "id": "pieces", "do": "List the pieces, one per line.", "by": "algorithm", "run": "cat pieces.txt" },
    { "id": "rounds", "do": "Build the round {{item}}.", "by": "plan", "plan": "round", "for_each": "pieces",
      "one_by_one": true, "asked": { "piece": "{{item}}", "branch": "v3" } }
  ]
}"#;

#[test]
fn a_plan_s_step_asks_with_named_texts() {
    let plan: Plan = serde_json::from_str(PLAN).expect("a plan");
    let fields = BTreeMap::from([
        ("branch".to_owned(), "v3".to_owned()),
        ("piece".to_owned(), "{{item}}".to_owned()),
    ]);
    assert_eq!(plan.steps[1].asked, Some(Asked::Fields(fields)));
    assert_eq!(
        plan.steps[1].asked.as_ref().map(Asked::texts),
        Some(vec!["v3", "{{item}}"])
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
        words.contains("asked “branch: v3, piece: {{item}}”"),
        "{words}"
    );
    assert!(words.contains("one after the other"), "{words}");
}
