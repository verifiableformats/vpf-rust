//! A plan, as the file says it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The `$schema` of version 1.1.
pub const SCHEMA: &str = "vpf/1.1";

/// A plan: what the person wishes, when a run starts, how far it may go, and its steps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    /// Always [`SCHEMA`].
    #[serde(rename = "$schema")]
    pub schema: String,
    /// What the person wants, in their words.
    pub wish: String,
    /// When a run starts. When someone asks for it when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<Starts>,
    /// How far one run may go.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<Limits>,
    /// The steps, done in the order written.
    pub steps: Vec<Step>,
}

impl Plan {
    /// The plan as JSON text.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// The step with this id.
    pub fn step(&self, id: &str) -> Option<&Step> {
        self.steps.iter().find(|step| step.id == id)
    }

    /// When a run starts, with the default filled in.
    pub fn start(&self) -> Start {
        self.start
            .as_ref()
            .map_or(Start::Asked, |starts| starts.on.clone())
    }

    /// The date and time before which no run starts, when the start names one.
    pub fn runs_from(&self) -> Option<&str> {
        self.start.as_ref()?.from.as_deref()
    }

    /// The date and time after which no run starts, when the start names one.
    pub fn runs_until(&self) -> Option<&str> {
        self.start.as_ref()?.until.as_deref()
    }

    /// How far one run may go, with the defaults filled in.
    pub fn limits(&self) -> Limits {
        let limits = self.limits.clone().unwrap_or_default();
        Limits {
            repeats: Some(limits.repeats.unwrap_or(3)),
            ..limits
        }
    }
}

/// The `start` of a plan: its kind, and the dates between which runs start.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Starts {
    /// When a run starts.
    #[serde(flatten)]
    pub on: Start,
    /// No run starts before this date and time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// No run starts after this date and time; a run already going goes on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
}

impl From<Start> for Starts {
    fn from(on: Start) -> Self {
        Self {
            on,
            from: None,
            until: None,
        }
    }
}

/// When a run starts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "on", rename_all = "snake_case")]
pub enum Start {
    /// When the person asks for it.
    Asked,
    /// On these days at this time of day.
    Schedule {
        /// The days of the week.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        days: Vec<Day>,
        /// The days of the month, 1 to 31; past the end of a month, its last day.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        dates: Vec<i64>,
        /// The time of day, `HH:MM`.
        time: String,
    },
    /// Every so many minutes.
    Every {
        /// How many.
        minutes: u32,
    },
    /// When a file of the folder that matches one of the paths changes.
    Files {
        /// Paths or patterns inside the folder.
        paths: Vec<String>,
    },
    /// When another program asks the runner.
    Request,
}

/// A day of the week.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Day {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

/// How far one run may go.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Limits {
    /// How many times refused work may be done again before the person is asked. 3 when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeats: Option<u32>,
    /// When a run must be done: a date and time with its offset, or a duration from its start.
    /// No limit when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline: Option<String>,
    /// The most one run may cost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    /// The most all runs may cost in a calendar month.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub month: Option<f64>,
}

/// One step: what to do, who does it and what proves it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Step {
    /// What the other steps call it.
    pub id: String,
    /// What to do, in words.
    #[serde(rename = "do")]
    pub what: String,
    /// Who does it.
    pub by: By,
    /// What proves the work: one proof or a list, as the file wrote it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<Proofs>,
    /// The earlier steps it waits for. When absent, it waits for the step written before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<Vec<String>>,
    /// When it must be done: a date and time with its offset, or a duration from its start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline: Option<String>,
    /// The soonest it may start: a date and time with its offset, or a wait after the steps it
    /// waits for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_before: Option<String>,
    /// The answers it may give, one of which it gives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choices: Option<Vec<String>>,
    /// The one answer of an earlier step it is done for, as `{ "step": "answer" }`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<BTreeMap<String, String>>,
    /// The earlier step for each item of whose answer it is done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub for_each: Option<String>,
    /// With `for_each`, `true` does the items one after the other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub one_by_one: Option<bool>,
    /// `true` when its work cannot be undone: the person approves before it starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub irreversible: Option<bool>,
    /// The command an algorithm runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    /// Who is behind a command that fails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_fail: Option<OnFail>,
    /// The agent that does the step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// The model the agent uses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The only kinds of tools the agent may use.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Tool>>,
    /// The person or the group that does a person's step. The person who asked when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<Ids>,
    /// The other plan that runs as this step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    /// What a plan's step asks the plan it names: its `{{asked}}`. The step's `do` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<Asked>,
}

/// What a plan's step asks the plan it names: one text, or named values that plan reads as `{{asked.name}}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Asked {
    /// One text, read as `{{asked}}`.
    Text(String),
    /// Named values of any JSON kind, read as `{{asked.name}}`; `{{asked}}` is them all as a JSON object.
    Fields(BTreeMap<String, serde_json::Value>),
}

impl Asked {
    /// Its texts, where references may stand: the text alone, or every text inside the named values, however
    /// deep, in the order of the names.
    pub fn texts(&self) -> Vec<&str> {
        fn inside<'a>(value: &'a serde_json::Value, texts: &mut Vec<&'a str>) {
            match value {
                serde_json::Value::String(text) => texts.push(text),
                serde_json::Value::Array(items) => {
                    for item in items {
                        inside(item, texts);
                    }
                }
                serde_json::Value::Object(fields) => {
                    for item in fields.values() {
                        inside(item, texts);
                    }
                }
                _ => {}
            }
        }
        match self {
            Self::Text(text) => vec![text.as_str()],
            Self::Fields(fields) => {
                let mut texts = Vec::new();
                for value in fields.values() {
                    inside(value, &mut texts);
                }
                texts
            }
        }
    }

    /// Whether it says nothing: a blank text, no named text, or a blank name.
    pub fn is_blank(&self) -> bool {
        match self {
            Self::Text(text) => text.trim().is_empty(),
            Self::Fields(fields) => {
                fields.is_empty() || fields.keys().any(|name| name.trim().is_empty())
            }
        }
    }
}

impl Step {
    /// Whether its items are done one after the other.
    pub fn one_by_one(&self) -> bool {
        self.one_by_one == Some(true)
    }

    /// Whether its work cannot be undone.
    pub fn irreversible(&self) -> bool {
        self.irreversible == Some(true)
    }

    /// The step's proofs, in order.
    pub fn proofs(&self) -> &[Proof] {
        match &self.proof {
            None => &[],
            Some(Proofs::One(proof)) => std::slice::from_ref(proof),
            Some(Proofs::Many(proofs)) => proofs,
        }
    }
}

/// The id of one person, or the ids of a group whose members answer as one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Ids {
    /// One person.
    One(String),
    /// A group: any one of them answers for all.
    Many(Vec<String>),
}

impl Ids {
    /// The ids, in order.
    pub fn list(&self) -> &[String] {
        match self {
            Self::One(id) => std::slice::from_ref(id),
            Self::Many(ids) => ids,
        }
    }
}

/// Who does a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum By {
    /// An agent does what `do` says.
    Agent,
    /// The command in `run` is the work.
    Algorithm,
    /// The person is asked and answers.
    Person,
    /// Another plan runs as this step.
    Plan,
}

/// Who is behind a command that fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnFail {
    /// An agent fixes what stands in the command's way.
    Agent,
}

/// A kind of tools an agent may use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Tool {
    Read,
    Write,
    Commands,
    Internet,
    Screen,
}

/// One proof or a list, as the file wrote it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)] // Mirrors the file as written; a plan holds at most 200 steps.
pub enum Proofs {
    /// One proof.
    One(Proof),
    /// A list of proofs, asked in order.
    Many(Vec<Proof>),
}

/// How the work of a step is known to be done.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Proof {
    /// Who proves.
    pub by: Prover,
    /// The command an algorithm runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    /// What the work must leave in the folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs: Option<Vec<Need>>,
    /// What another agent must find true of the work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<String>,
    /// The agent that judges.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// The model the judging agent uses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The only kinds of tools the judging agent may use, of `read` and `internet`. `read` alone when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Tool>>,
    /// What the person is asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask: Option<String>,
    /// The person or the group asked. The person who asked for the run when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<Ids>,
    /// Earlier steps a refusal may send the work back to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back_to: Option<Vec<String>>,
    /// The one answer of its own step, or of a step its step waits for, it is asked for, as `{ "step": "answer" }`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<BTreeMap<String, String>>,
}

impl Proof {
    /// The needs of the proof, none when absent.
    pub fn needs(&self) -> &[Need] {
        self.needs.as_deref().unwrap_or_default()
    }
}

/// Who proves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Prover {
    /// A command, or the needs, with no model.
    Algorithm,
    /// Another agent, that only reads.
    Agent,
    /// The person.
    Person,
}

/// One thing the work must leave in the folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "need", rename_all = "snake_case")]
pub enum Need {
    /// Files that match a pattern.
    Files {
        /// The pattern, where `*` stands for any text within a name.
        path: String,
        /// How many at least. 1 when absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at_least: Option<u32>,
    },
    /// A folder with something in it.
    Folder {
        /// Which.
        path: String,
    },
    /// A file that names each file that matches a pattern.
    Names {
        /// The file that names them.
        path: String,
        /// The pattern of the files it names.
        files: String,
    },
    /// A page with these headings, each with words under it.
    Headings {
        /// The page.
        path: String,
        /// Its headings.
        headings: Vec<String>,
    },
    /// A version-control repository.
    Repository {
        /// Its folder.
        path: String,
        /// The branch it must be on.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        branch: Option<String>,
    },
}

impl Need {
    /// The path the need is about.
    pub fn path(&self) -> &str {
        match self {
            Self::Files { path, .. }
            | Self::Folder { path }
            | Self::Names { path, .. }
            | Self::Headings { path, .. }
            | Self::Repository { path, .. } => path,
        }
    }
}
