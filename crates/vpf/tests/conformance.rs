//! Every conformance case of the specification, and every example.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn cases() -> Vec<serde_json::Value> {
    let text = fs::read_to_string(root().join("conformance/cases.json")).expect("cases.json");
    let cases: serde_json::Value = serde_json::from_str(&text).expect("cases.json is JSON");
    cases["cases"].as_array().expect("a list of cases").clone()
}

fn found(text: &str) -> BTreeSet<&'static str> {
    vpf::check(text)
        .problems
        .iter()
        .map(|problem| problem.reason.as_str())
        .collect()
}

#[test]
fn every_case_is_checked_as_the_specification_says() {
    let mut failures = Vec::new();
    for case in cases() {
        let name = case["plan"].as_str().expect("a plan name");
        let text = fs::read_to_string(root().join("conformance/plans").join(name))
            .expect("the case's plan");
        let found = found(&text);
        if case["valid"].as_bool() == Some(true) {
            if !found.is_empty() {
                failures.push(format!("{name}: valid, and the checker found {found:?}"));
            }
            continue;
        }
        let expected: BTreeSet<&str> = case["reasons"]
            .as_array()
            .expect("reasons")
            .iter()
            .map(|reason| reason.as_str().expect("a reason"))
            .collect();
        if found != expected {
            failures.push(format!("{name}: expected {expected:?}, found {found:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_example_may_run() {
    for entry in fs::read_dir(root().join("examples")).expect("examples") {
        let path = entry.expect("an entry").path();
        let report = vpf::check(&fs::read_to_string(&path).expect("an example"));
        assert!(
            report.problems.is_empty(),
            "{}: {:?}",
            path.display(),
            report.problems
        );
        assert!(report.plan.is_some(), "{}: no plan", path.display());
    }
}

#[test]
fn the_reasons_are_those_of_the_specification() {
    let expected: BTreeSet<String> = cases()
        .iter()
        .flat_map(|case| case["reasons"].as_array().cloned().unwrap_or_default())
        .map(|reason| reason.as_str().expect("a reason").to_owned())
        .collect();
    let ours: BTreeSet<String> = vpf::Reason::ALL
        .iter()
        .map(|reason| reason.as_str().to_owned())
        .collect();
    assert_eq!(ours, expected);
    for reason in vpf::Reason::ALL {
        assert!(
            !reason.sentence().is_empty(),
            "{} has no sentence",
            reason.as_str()
        );
    }
}

#[test]
fn a_plan_that_may_run_is_written_back_as_it_was_read() {
    let text = fs::read_to_string(root().join("examples/monthly-sales-report.vpf.json"))
        .expect("the example");
    let plan = vpf::check(&text).plan.expect("a plan");
    let written: serde_json::Value = serde_json::from_str(&plan.to_json()).expect("JSON");
    let read: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(written, read);
}
