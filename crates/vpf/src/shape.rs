//! Whether a JSON value has the shape of a plan, as the JSON Schema says.

use serde_json::{Map, Value};

const BY: [&str; 4] = ["agent", "algorithm", "person", "plan"];
const PROVER: [&str; 3] = ["algorithm", "agent", "person"];
const TOOLS: [&str; 5] = ["read", "write", "commands", "internet", "screen"];
const DAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
const STEP_FIELDS: [&str; 20] = [
    "id",
    "do",
    "by",
    "proof",
    "after",
    "deadline",
    "not_before",
    "choices",
    "when",
    "for_each",
    "one_by_one",
    "irreversible",
    "run",
    "on_fail",
    "agent",
    "model",
    "tools",
    "person",
    "plan",
    "asked",
];
const PROOF_FIELDS: [&str; 11] = [
    "by", "run", "needs", "check", "agent", "model", "tools", "ask", "person", "back_to", "when",
];

type Test = fn(&Value) -> bool;
/// The fields a kind of need must have, and those it may have.
type Fields = (
    &'static [(&'static str, Test)],
    &'static [(&'static str, Test)],
);

fn is_text(value: &Value) -> bool {
    value.is_string()
}

fn is_count(value: &Value) -> bool {
    value
        .as_u64()
        .is_some_and(|count| u32::try_from(count).is_ok())
}

fn is_number(value: &Value) -> bool {
    value.is_number()
}

fn is_texts(value: &Value) -> bool {
    value
        .as_array()
        .is_some_and(|items| items.iter().all(Value::is_string))
}

/// One id, or a list of them.
fn is_ids(value: &Value) -> bool {
    value.is_string() || is_texts(value)
}

/// An object whose values are all texts.
fn is_answers(value: &Value) -> bool {
    value
        .as_object()
        .is_some_and(|answers| answers.values().all(Value::is_string))
}

fn one_of(value: &Value, allowed: &[&str]) -> bool {
    value.as_str().is_some_and(|text| allowed.contains(&text))
}

/// What is wrong with the shape, as short details. Empty when the value is a plan's.
pub(crate) fn shape(plan: &Value) -> Vec<String> {
    let mut wrong = Vec::new();
    let Some(plan) = plan.as_object() else {
        return vec!["the file is not one object".to_owned()];
    };
    match plan.get("$schema") {
        Some(Value::String(schema)) if schema == crate::SCHEMA => {}
        Some(other) => return vec![format!("$schema is {other}, not \"vpf/1.1\"")],
        None => return vec!["$schema is missing".to_owned()],
    }
    let mut out = Shape { wrong: &mut wrong };
    out.only(plan, &["$schema", "wish", "start", "limits", "steps"], "");
    out.need(plan, "wish", is_text, "");
    out.need(plan, "steps", Value::is_array, "");
    if let Some(start) = plan.get("start") {
        out.start(start);
    }
    if let Some(limits) = plan.get("limits") {
        if let Some(limits) = limits.as_object() {
            out.only(limits, &["repeats", "deadline", "cost", "month"], "limits.");
            out.may(limits, "repeats", is_count, "limits.");
            out.may(limits, "deadline", is_text, "limits.");
            out.may(limits, "cost", is_number, "limits.");
            out.may(limits, "month", is_number, "limits.");
        } else {
            out.wrong.push("limits has the wrong type".to_owned());
        }
    }
    if let Some(steps) = plan.get("steps").and_then(Value::as_array) {
        for (n, step) in steps.iter().enumerate() {
            out.step(step, &format!("step {}: ", n + 1));
        }
    }
    wrong
}

struct Shape<'a> {
    wrong: &'a mut Vec<String>,
}

impl Shape<'_> {
    fn only(&mut self, object: &Map<String, Value>, allowed: &[&str], at: &str) {
        for key in object.keys() {
            if !allowed.contains(&key.as_str()) {
                self.wrong
                    .push(format!("{at}{key} is not a field of VPF 1.1"));
            }
        }
    }

    fn need(&mut self, object: &Map<String, Value>, key: &str, test: Test, at: &str) {
        match object.get(key) {
            None => self.wrong.push(format!("{at}{key} is missing")),
            Some(value) if !test(value) => self.wrong.push(format!("{at}{key} has the wrong type")),
            Some(_) => {}
        }
    }

    fn may(&mut self, object: &Map<String, Value>, key: &str, test: Test, at: &str) {
        if object.get(key).is_some_and(|value| !test(value)) {
            self.wrong.push(format!("{at}{key} has the wrong type"));
        }
    }

    fn start(&mut self, start: &Value) {
        let kind = start.get("on").and_then(Value::as_str);
        // Each field, its test and whether a start of that kind needs it.
        let fields: &[(&str, Test, bool)] = match kind {
            Some("asked" | "request") => &[],
            Some("schedule") => &[
                (
                    "days",
                    |v| {
                        v.as_array()
                            .is_some_and(|d| d.iter().all(|d| one_of(d, &DAYS)))
                    },
                    false,
                ),
                (
                    "dates",
                    |v| v.as_array().is_some_and(|d| d.iter().all(Value::is_i64)),
                    false,
                ),
                ("time", is_text, true),
            ],
            Some("every") => &[("minutes", is_count, true)],
            Some("files") => &[("paths", is_texts, true)],
            _ => {
                self.wrong
                    .push("start.on is not a kind of start".to_owned());
                return;
            }
        };
        let Some(start) = start.as_object() else {
            return;
        };
        let mut allowed = vec!["on", "from", "until"];
        allowed.extend(fields.iter().map(|(key, _, _)| *key));
        self.only(start, &allowed, "start.");
        self.may(start, "from", is_text, "start.");
        self.may(start, "until", is_text, "start.");
        for (key, test, needed) in fields {
            if *needed {
                self.need(start, key, *test, "start.");
            } else {
                self.may(start, key, *test, "start.");
            }
        }
    }

    fn step(&mut self, step: &Value, at: &str) {
        let Some(step) = step.as_object() else {
            self.wrong.push(format!("{at}is not an object"));
            return;
        };
        self.only(step, &STEP_FIELDS, at);
        self.need(step, "id", is_text, at);
        self.need(step, "do", is_text, at);
        self.need(step, "by", |v| one_of(v, &BY), at);
        for key in [
            "run",
            "agent",
            "model",
            "plan",
            "deadline",
            "not_before",
            "for_each",
        ] {
            self.may(step, key, is_text, at);
        }
        self.may(step, "asked", |v| is_text(v) || v.is_object(), at);
        self.may(step, "one_by_one", Value::is_boolean, at);
        self.may(step, "irreversible", Value::is_boolean, at);
        for key in ["after", "choices"] {
            self.may(step, key, is_texts, at);
        }
        self.may(step, "when", is_answers, at);
        self.may(step, "person", is_ids, at);
        self.may(step, "on_fail", |v| v == "agent", at);
        self.may(
            step,
            "tools",
            |v| {
                v.as_array()
                    .is_some_and(|t| t.iter().all(|t| one_of(t, &TOOLS)))
            },
            at,
        );
        let proofs: Vec<&Value> = match step.get("proof") {
            None => Vec::new(),
            Some(Value::Object(_)) => vec![&step["proof"]],
            Some(Value::Array(proofs)) => proofs.iter().collect(),
            Some(_) => {
                self.wrong.push(format!("{at}proof has the wrong type"));
                Vec::new()
            }
        };
        for proof in proofs {
            self.proof(proof, &format!("{at}proof."));
        }
    }

    fn proof(&mut self, proof: &Value, at: &str) {
        let Some(proof) = proof.as_object() else {
            self.wrong.push(format!("{at}is not an object"));
            return;
        };
        self.only(proof, &PROOF_FIELDS, at);
        self.need(proof, "by", |v| one_of(v, &PROVER), at);
        for key in ["run", "check", "agent", "model", "ask"] {
            self.may(proof, key, is_text, at);
        }
        self.may(proof, "person", is_ids, at);
        self.may(proof, "back_to", is_texts, at);
        self.may(proof, "when", is_answers, at);
        self.may(
            proof,
            "tools",
            |v| {
                v.as_array()
                    .is_some_and(|t| t.iter().all(|t| one_of(t, &TOOLS)))
            },
            at,
        );
        match proof.get("needs") {
            None => {}
            Some(Value::Array(needs)) => {
                for need in needs {
                    self.need_shape(need, at);
                }
            }
            Some(_) => self.wrong.push(format!("{at}needs has the wrong type")),
        }
    }

    fn need_shape(&mut self, need: &Value, at: &str) {
        let at = format!("{at}need.");
        let kind = need.get("need").and_then(Value::as_str);
        let (required, optional): Fields = match kind {
            Some("files") => (&[("path", is_text)], &[("at_least", is_count)]),
            Some("folder") => (&[("path", is_text)], &[]),
            Some("names") => (&[("path", is_text), ("files", is_text)], &[]),
            Some("headings") => (&[("path", is_text), ("headings", is_texts)], &[]),
            Some("repository") => (&[("path", is_text)], &[("branch", is_text)]),
            _ => {
                self.wrong.push(format!("{at}need is not a kind of need"));
                return;
            }
        };
        let Some(need) = need.as_object() else { return };
        let mut allowed = vec!["need"];
        allowed.extend(required.iter().chain(optional).map(|(key, _)| *key));
        self.only(need, &allowed, &at);
        for (key, test) in required {
            self.need(need, key, *test, &at);
        }
        for (key, test) in optional {
            self.may(need, key, *test, &at);
        }
    }
}
