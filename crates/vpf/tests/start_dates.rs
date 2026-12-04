//! A start may say from and until when runs start.

use vpf::{Plan, Start};

const PLAN: &str = r#"{
  "$schema": "vpf/1.1",
  "wish": "The monthly sales report",
  "start": { "on": "schedule", "dates": [1], "time": "08:00", "from": "2027-01-15T00:00-03:00", "until": "2027-06-30T23:59-03:00" },
  "steps": [{ "id": "numbers", "do": "Export the sales.", "by": "algorithm", "run": "export-sales" }]
}"#;

#[test]
fn a_start_keeps_its_kind_and_its_dates() {
    let plan: Plan = serde_json::from_str(PLAN).expect("a plan");
    assert!(matches!(plan.start(), Start::Schedule { .. }));
    assert_eq!(plan.runs_from(), Some("2027-01-15T00:00-03:00"));
    assert_eq!(plan.runs_until(), Some("2027-06-30T23:59-03:00"));
}

#[test]
fn a_start_with_dates_is_written_back_as_it_was() {
    let plan: Plan = serde_json::from_str(PLAN).expect("a plan");
    let again: serde_json::Value = serde_json::from_str(&plan.to_json()).expect("JSON");
    let first: serde_json::Value = serde_json::from_str(PLAN).expect("JSON");
    assert_eq!(again["start"], first["start"]);
}

#[test]
fn a_plan_without_dates_has_none() {
    let plan: Plan = serde_json::from_str(&PLAN.replace(
        r#", "from": "2027-01-15T00:00-03:00", "until": "2027-06-30T23:59-03:00""#,
        "",
    ))
    .expect("a plan");
    assert_eq!(plan.runs_from(), None);
    assert_eq!(plan.runs_until(), None);
}
