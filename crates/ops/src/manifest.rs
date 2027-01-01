//! The plan manifest: one TOML, YAML or JSON file that holds a whole plan.

use crate::Fail;
use crate::plan::{argv, knowledge_check};
use crate::project;
use asd_check::{CheckSpec, CommandSpec, ManualSpec, MetricSpec};
use asd_core::model::Kind;
use asd_store::{Edit, Entry};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// A commented example, printed by `asd plan new`.
pub const TEMPLATE: &str = include_str!("plan-template.toml");
/// The same example in YAML. A test proves both hold the same plan.
pub const TEMPLATE_YAML: &str = include_str!("plan-template.yaml");

/// How a plan file is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Toml,
    Yaml,
    Json,
}

impl Format {
    /// Parse a `--format` value.
    pub fn parse(s: &str) -> Result<Format, Fail> {
        match s.to_ascii_lowercase().as_str() {
            "toml" => Ok(Format::Toml),
            "yaml" | "yml" => Ok(Format::Yaml),
            "json" => Ok(Format::Json),
            _ => Err(Fail::usage(format!(
                "unknown plan format {s:?}; use toml, yaml or json"
            ))),
        }
    }
    /// The format a file name says, if it says one.
    pub fn of(file: &Path) -> Option<Format> {
        let ext = file.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "toml" => Some(Format::Toml),
            "yaml" | "yml" => Some(Format::Yaml),
            "json" => Some(Format::Json),
            _ => None,
        }
    }
    /// Guess the format of text with no name. JSON starts with a brace. TOML sets its keys with
    /// `=`, or opens a `[table]`; YAML uses `key:`, `---` or a `- ` list. The first line that
    /// is not blank or a comment decides, and TOML wins when it is unclear.
    pub fn sniff(text: &str) -> Format {
        let first = text
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with('#'))
            .unwrap_or_default();
        if first.starts_with('{') {
            return Format::Json;
        }
        if first.starts_with('[') {
            return Format::Toml;
        }
        let yaml = first == "---"
            || first.starts_with("- ")
            || first
                .find(':')
                .is_some_and(|c| first.find('=').is_none_or(|e| c < e));
        if yaml { Format::Yaml } else { Format::Toml }
    }
    /// Name used in messages and `--format`.
    pub fn as_str(self) -> &'static str {
        match self {
            Format::Toml => "toml",
            Format::Yaml => "yaml",
            Format::Json => "json",
        }
    }
}
/// The format version this build reads and writes.
pub const VERSION: u32 = 1;

fn is_false(b: &bool) -> bool {
    !b
}

/// A plan for asd: missions, goals with checks, and tasks.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Format version: 1.
    pub asd: u32,
    /// Name of the plan. Applying a file with the same name updates the same items.
    pub plan: String,
    /// Why: each holds missions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub campaigns: Vec<Campaign>,
    /// What to deliver, outside any campaign in this file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missions: Vec<Mission>,
    /// Goals to add to missions that already exist. Each needs `parent`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goals: Vec<Goal>,
    /// Tasks to add to goals that already exist. Each needs `parent`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tasks: Vec<Task>,
}

/// Why: an intent and an end state.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Campaign {
    /// Short name, unique in the file. Keep it when you edit. Letters, digits, `-`, `_` and `.`.
    pub key: String,
    /// One line.
    pub title: String,
    /// Markdown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// 0 (critical) to 4 (backlog). 2 if left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 0, max = 4))]
    pub priority: Option<i64>,
    /// Who answers for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Keys or IDs that must finish first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_by: Vec<String>,
    /// Its missions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missions: Vec<Mission>,
}

/// What will be delivered.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Mission {
    /// Short name, unique in the file. Keep it when you edit. Letters, digits, `-`, `_` and `.`.
    pub key: String,
    /// One line.
    pub title: String,
    /// ID of an existing campaign. Only for a mission at the top of the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Markdown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// 0 (critical) to 4 (backlog). 2 if left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 0, max = 4))]
    pub priority: Option<i64>,
    /// Who answers for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Keys or IDs that must finish first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_by: Vec<String>,
    /// What must be true for it to be done.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goals: Vec<Goal>,
}

/// What must be true, proved by checks.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Goal {
    /// Short name, unique in the file. Keep it when you edit. Letters, digits, `-`, `_` and `.`.
    pub key: String,
    /// One line.
    pub title: String,
    /// ID of an existing mission. Only for a goal at the top of the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Markdown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// 0 (critical) to 4 (backlog). 2 if left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 0, max = 4))]
    pub priority: Option<i64>,
    /// Who answers for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Keys or IDs that must finish first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_by: Vec<String>,
    /// How to prove it. At least one must be required.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<Check>,
    /// Work towards it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tasks: Vec<Task>,
}

/// What an agent does next.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Task {
    /// Short name, unique in the file. Keep it when you edit. Letters, digits, `-`, `_` and `.`.
    pub key: String,
    /// One line.
    pub title: String,
    /// ID of an existing goal. Only for a task at the top of the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Markdown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// 0 (critical) to 4 (backlog). 2 if left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 0, max = 4))]
    pub priority: Option<i64>,
    /// Who answers for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Keys or IDs that must finish first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_by: Vec<String>,
}

/// How to prove a goal.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(
    untagged,
    expecting = "a check is a command, { run = \"...\" } with optional expect, timeout and optional, { ask = \"...\" }, { knowledge = \"folder\" }, or { metric = \"slo-id\" }"
)]
pub enum Check {
    /// A command that must exit 0. Never run by a shell.
    Line(String),
    /// A command with settings.
    Run(Run),
    /// A question a person answers.
    Ask(Ask),
    /// A knowledge bundle that must have no errors.
    Knowledge(Know),
    /// A service level that must not be missed.
    Metric(Level),
}
/// A service level that must not be missed. A person sets it with `asd levels apply`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Level {
    /// The SLO's ID.
    pub metric: String,
    /// Report it, but do not require it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub optional: bool,
}
/// A knowledge bundle that must have no errors.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Know {
    /// Its folder in this repository.
    pub knowledge: String,
    /// Report it, but do not require it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub optional: bool,
}
/// A command with settings.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Run {
    /// The command, as one line or as a list of arguments. Never run by a shell.
    pub run: Words,
    /// Exit code that counts as a pass. 0 if left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect: Option<i32>,
    /// Time limit, such as 90s or 20m. 10m if left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout: Option<String>,
    /// Report it, but do not require it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub optional: bool,
}
/// A question a person answers.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The question.
    pub ask: String,
    /// Report it, but do not require it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub optional: bool,
}
/// A command.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Words {
    /// One line, split like a shell would, but without running one.
    Line(String),
    /// Program and arguments.
    List(Vec<String>),
}

impl Check {
    fn spec(&self) -> Result<(CheckSpec, bool), Fail> {
        let command = |argv, expect, timeout: &str| -> Result<CheckSpec, Fail> {
            Ok(CheckSpec::Command(CommandSpec {
                argv,
                expect,
                timeout_s: u64::try_from(project::duration(timeout)? / 1000).unwrap_or(1),
            }))
        };
        Ok(match self {
            Check::Line(s) => (command(argv(s)?, 0, "10m")?, true),
            Check::Run(r) => {
                let words = match &r.run {
                    Words::Line(s) => argv(s)?,
                    Words::List(v) => v.clone(),
                };
                let timeout = r.timeout.as_deref().unwrap_or("10m");
                (command(words, r.expect.unwrap_or(0), timeout)?, !r.optional)
            }
            Check::Ask(a) => (
                CheckSpec::Manual(ManualSpec {
                    manual: a.ask.clone(),
                }),
                !a.optional,
            ),
            Check::Knowledge(k) => (knowledge_check(&k.knowledge)?, !k.optional),
            Check::Metric(m) => (
                CheckSpec::Metric(MetricSpec {
                    metric: m.metric.clone(),
                }),
                !m.optional,
            ),
        })
    }
    /// The shortest way to write a stored check.
    pub fn from_spec(spec: &CheckSpec, required: bool) -> Check {
        match spec {
            CheckSpec::Metric(m) => Check::Metric(Level {
                metric: m.metric.clone(),
                optional: !required,
            }),
            CheckSpec::Knowledge(k) => Check::Knowledge(Know {
                knowledge: k.knowledge.clone(),
                optional: !required,
            }),
            CheckSpec::Manual(m) => Check::Ask(Ask {
                ask: m.manual.clone(),
                optional: !required,
            }),
            CheckSpec::Command(c) => {
                // A line is easier to read, but only if it comes back as the same arguments.
                let line = c.argv.join(" ");
                let same = argv(&line).is_ok_and(|v| v == c.argv);
                let plain = c.expect == 0 && c.timeout_s == 600 && required;
                if same && plain {
                    return Check::Line(line);
                }
                Check::Run(Run {
                    run: if same {
                        Words::Line(line)
                    } else {
                        Words::List(c.argv.clone())
                    },
                    expect: (c.expect != 0).then_some(c.expect),
                    timeout: (c.timeout_s != 600).then(|| format!("{}s", c.timeout_s)),
                    optional: !required,
                })
            }
        }
    }
}

fn name(what: &str, s: &str) -> Result<(), Fail> {
    let ok = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    if s.is_empty() || s.len() > 64 || !s.chars().all(ok) {
        return Err(Fail::rule(format!(
            "{what} {s:?} must be 1 to 64 letters, digits, dashes, underscores or dots"
        )));
    }
    Ok(())
}

macro_rules! entry {
    ($kind:expr, $i:expr, $parent:expr, $checks:expr) => {{
        name("key", &$i.key)?;
        Entry {
            key: $i.key.clone(),
            kind: $kind,
            parent: $parent,
            stated: Edit {
                title: Some($i.title.clone()),
                body: $i.body.clone(),
                priority: $i.priority,
                severity: None,
                owner: $i.owner.clone(),
            },
            blocked_by: $i.blocked_by.clone(),
            checks: $checks,
        }
    }};
}

/// A nested item gets its parent from where it stands, so `parent` there is a mistake.
fn under(key: &str, stated: &Option<String>, above: Option<&str>) -> Result<Option<String>, Fail> {
    match (stated, above) {
        (Some(_), Some(a)) => Err(Fail::rule(format!(
            "{key:?} is nested under {a:?}, so it cannot also have a parent"
        ))),
        (s, a) => Ok(s.clone().or(a.map(String::from))),
    }
}

impl Manifest {
    /// Parse TOML, YAML or JSON. `source` names it in errors.
    pub fn parse(text: &str, format: Format, source: &str) -> Result<Manifest, Fail> {
        let bad = |e: String| {
            Fail::rule(format!("{source}: {}", e.trim()))
                .hint("asd plan new prints an example, and asd plan schema the format")
        };
        let m: Manifest = match format {
            Format::Json => serde_json::from_str(text).map_err(|e| bad(e.to_string()))?,
            Format::Toml => toml::from_str(text).map_err(|e| bad(e.to_string()))?,
            // One document only, duplicate keys refused, and aliases within a budget.
            Format::Yaml => serde_saphyr::from_str(text).map_err(|e| {
                let e = e.to_string();
                // The library's own advice is about its API, not about the file.
                let e = e.replace(", set DuplicateKeyPolicy in Options if acceptable", "");
                let e = e.replace(
                    "; use from_str_multiple or from_str_multiple_with_options",
                    "",
                );
                bad(e)
            })?,
        };
        if m.asd != VERSION {
            return Err(bad(format!(
                "format version {} is not supported; this asd reads version {VERSION}",
                m.asd
            )));
        }
        name("plan name", &m.plan)?;
        Ok(m)
    }
    /// Every item, parents first.
    pub fn entries(&self) -> Result<Vec<Entry>, Fail> {
        let mut out = vec![];
        for c in &self.campaigns {
            out.push(entry!(Kind::Campaign, c, None, vec![]));
            for m in &c.missions {
                mission(m, Some(&c.key), &mut out)?;
            }
        }
        for m in &self.missions {
            mission(m, None, &mut out)?;
        }
        for g in &self.goals {
            goal(g, None, &mut out)?;
        }
        for t in &self.tasks {
            task(t, None, &mut out)?;
        }
        if out.is_empty() {
            return Err(Fail::rule("the plan has no items"));
        }
        Ok(out)
    }
    /// Write the manifest in a format.
    pub fn render(&self, format: Format) -> Result<String, Fail> {
        let io = |e: String| Fail::io(format!("writing the plan as {}: {e}", format.as_str()));
        match format {
            Format::Toml => toml::to_string_pretty(self).map_err(|e| io(e.to_string())),
            Format::Yaml => serde_saphyr::to_string(self).map_err(|e| io(e.to_string())),
            Format::Json => serde_json::to_string_pretty(self)
                .map(|s| s + "\n")
                .map_err(|e| io(e.to_string())),
        }
    }
    /// JSON Schema of the format.
    pub fn schema() -> serde_json::Value {
        serde_json::json!(schemars::schema_for!(Manifest))
    }
}
fn mission(m: &Mission, above: Option<&str>, out: &mut Vec<Entry>) -> Result<(), Fail> {
    let parent = under(&m.key, &m.parent, above)?;
    out.push(entry!(Kind::Mission, m, parent, vec![]));
    m.goals.iter().try_for_each(|g| goal(g, Some(&m.key), out))
}
fn goal(g: &Goal, above: Option<&str>, out: &mut Vec<Entry>) -> Result<(), Fail> {
    let checks = g.checks.iter().map(Check::spec).collect::<Result<_, _>>()?;
    let parent = under(&g.key, &g.parent, above)?;
    out.push(entry!(Kind::Goal, g, parent, checks));
    g.tasks.iter().try_for_each(|t| task(t, Some(&g.key), out))
}
fn task(t: &Task, above: Option<&str>, out: &mut Vec<Entry>) -> Result<(), Fail> {
    let parent = under(&t.key, &t.parent, above)?;
    out.push(entry!(Kind::Task, t, parent, vec![]));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn value(text: &str, f: Format) -> serde_json::Value {
        serde_json::to_value(Manifest::parse(text, f, "test").unwrap()).unwrap()
    }
    #[test]
    fn the_yaml_example_is_the_toml_example() {
        let toml = value(TEMPLATE, Format::Toml);
        assert_eq!(value(TEMPLATE_YAML, Format::Yaml), toml);
        // Every format writes a plan that reads back the same.
        let m = Manifest::parse(TEMPLATE, Format::Toml, "test").unwrap();
        for f in [Format::Toml, Format::Yaml, Format::Json] {
            assert_eq!(value(&m.render(f).unwrap(), f), toml, "{f:?}");
        }
    }
    #[test]
    fn text_without_a_name_is_recognised() {
        for (text, want) in [
            ("{\"asd\": 1}", Format::Json),
            ("asd = 1\nplan = 'x'", Format::Toml),
            ("# comment\n\n[[missions]]", Format::Toml),
            ("plan = \"a:b\"", Format::Toml),
            ("asd: 1\nplan: x", Format::Yaml),
            ("# comment\nasd: 1", Format::Yaml),
            ("---\nasd: 1", Format::Yaml),
            ("title: a = b", Format::Yaml),
            ("", Format::Toml),
            (TEMPLATE, Format::Toml),
            (TEMPLATE_YAML, Format::Yaml),
        ] {
            assert_eq!(Format::sniff(text), want, "{text:?}");
        }
    }
    #[test]
    fn yaml_is_read_strictly() {
        let ok = "asd: 1\nplan: p\nmissions:\n  - key: m\n    title: no\n";
        let m = Manifest::parse(ok, Format::Yaml, "t").unwrap();
        // YAML 1.2: a bare `no` is text, not false.
        assert_eq!(m.missions[0].title, "no");
        for (why, text) in [
            ("duplicate key", "asd: 1\nplan: p\nplan: q\n"),
            (
                "unknown field",
                "asd: 1\nplan: p\nmissions:\n  - key: m\n    titel: x\n",
            ),
            ("two documents", "asd: 1\nplan: p\n---\nasd: 1\nplan: q\n"),
            ("version as text", "asd: '1'\nplan: p\n"),
            ("newer version", "asd: 2\nplan: p\n"),
        ] {
            let e = Manifest::parse(text, Format::Yaml, "p.yaml").unwrap_err();
            assert_eq!(e.exit, crate::exit::VALIDATION, "{why}");
            assert!(e.message.starts_with("p.yaml: "), "{why}: {}", e.message);
            assert!(!e.message.contains("Options"), "{why}: {}", e.message);
        }
    }
}
