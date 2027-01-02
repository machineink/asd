//! Command-line definition.

use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

/// asd: plan, claim, verify and close work, for coding agents and the people they work with.
///
/// Output is JSON unless stdout is a terminal. Errors are JSON envelopes
/// {"error": {kind, code, reason, message, hint?}} with stable exit codes.
///
/// Start with `asd guide`. Agents start with `asd prime`.
#[derive(Debug, Parser)]
#[command(
    name = "asd",
    version,
    propagate_version = true,
    arg_required_else_help = false
)]
pub struct Cli {
    /// Who is acting: agent:NAME, process:NAME, or human:NAME at a terminal. Give each parallel
    /// agent its own name.
    #[arg(long, global = true, env = "ASD_ACTOR", value_name = "ACTOR")]
    pub actor: Option<String>,
    /// Print JSON even in a terminal.
    #[arg(long, global = true, conflicts_with = "text")]
    pub json: bool,
    /// Print text even when piped.
    #[arg(long, global = true)]
    pub text: bool,
    /// Command.
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// Priorities run from 0 (critical) to 4 (backlog). A wrong one is a usage error, found before
/// anything is opened.
fn priority() -> clap::builder::RangedI64ValueParser<i64> {
    clap::value_parser!(i64).range(0..=4)
}

/// Fields shared by every `new` command.
#[derive(Debug, Args)]
pub struct NewArgs {
    /// Title.
    pub title: String,
    /// Parent ID.
    #[arg(long, value_name = "ID")]
    pub parent: Option<String>,
    /// Markdown body: intent, deliverable, outcome or definition of done.
    #[arg(long, default_value = "")]
    pub body: String,
    /// 0 (critical) to 4 (backlog).
    #[arg(long, default_value_t = 2, value_parser = priority())]
    pub priority: i64,
    /// Owner.
    #[arg(long)]
    pub owner: Option<String>,
    /// This waits for another item (repeatable).
    #[arg(long, value_name = "ID")]
    pub blocked_by: Vec<String>,
}

/// `new` for campaigns, missions and tasks.
#[derive(Debug, Subcommand)]
pub enum Make {
    /// Create one.
    New(NewArgs),
}
/// `new` for goals.
#[derive(Debug, Subcommand)]
pub enum MakeGoal {
    /// Create one.
    New {
        #[command(flatten)]
        new: NewArgs,
        /// Command that must succeed, such as "cargo test" (repeatable). Never run by a shell.
        #[arg(long, value_name = "COMMAND")]
        check: Vec<String>,
        /// Question a person must answer (repeatable).
        #[arg(long, value_name = "QUESTION")]
        manual_check: Vec<String>,
    },
}
/// `new` for bugs.
#[derive(Debug, Subcommand)]
pub enum MakeBug {
    /// Report one.
    New {
        #[command(flatten)]
        new: NewArgs,
        /// P0 (critical) to P4.
        #[arg(long)]
        severity: String,
        /// The task, bug, goal or mission that caused it. Bugs found after a mission was accepted
        /// are only counted as escaped if this is known.
        #[arg(long, value_name = "ID")]
        caused_by: Option<String>,
    },
}

/// Formats a plan file can be written in.
const PLAN_FORMATS: [&str; 4] = ["toml", "yaml", "yml", "json"];

/// Plan files.
#[derive(Debug, Subcommand)]
pub enum PlanCmd {
    /// Print a commented example to start from.
    New {
        /// File to write. It must not exist yet. Default: stdout.
        file: Option<PathBuf>,
        /// toml, yaml or json. Default: from the file name, else toml.
        #[arg(long, value_name = "FORMAT", value_parser = PLAN_FORMATS)]
        format: Option<String>,
    },
    /// Show what applying a plan file would do, without saving anything.
    Diff {
        /// TOML, YAML or JSON file, or - for stdin.
        file: PathBuf,
    },
    /// Create or update every item in a plan file, or none of them. Never removes anything.
    Apply {
        /// TOML, YAML or JSON file, or - for stdin.
        file: PathBuf,
    },
    /// Write unfinished work as a plan file, to edit and apply again.
    Export {
        /// Campaign, mission, goal or task.
        id: String,
        /// File to write. It must not exist yet. Default: stdout.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
        /// toml, yaml or json. Default: from the file name, else toml.
        #[arg(long, value_name = "FORMAT", value_parser = PLAN_FORMATS)]
        format: Option<String>,
    },
    /// Print the plan file format as JSON Schema.
    Schema,
}
/// Dependencies.
#[derive(Debug, Subcommand)]
pub enum DepCmd {
    /// Make one item wait for another.
    Add {
        /// The item that must finish first.
        blocker: String,
        /// The item that waits.
        #[arg(long, value_name = "ID")]
        blocks: String,
    },
    /// Stop one item waiting for another, such as a link added by mistake or one that makes two
    /// clones' plans wait for each other.
    Remove {
        /// The item it waited for.
        blocker: String,
        /// The item that waits.
        #[arg(long, value_name = "ID")]
        blocks: String,
    },
}
/// Checks.
#[derive(Debug, Subcommand)]
pub enum CheckCmd {
    /// Add a check. An approved goal needs approval again.
    Add {
        /// Goal.
        goal: String,
        /// Command that must succeed. Never run by a shell.
        #[arg(
            long,
            value_name = "COMMAND",
            required_unless_present_any = ["manual", "knowledge", "metric"],
            conflicts_with_all = ["manual", "knowledge", "metric"]
        )]
        command: Option<String>,
        /// Question a person must answer.
        #[arg(long, value_name = "QUESTION", conflicts_with_all = ["knowledge", "metric"])]
        manual: Option<String>,
        /// Folder of a knowledge bundle that must have no errors.
        #[arg(long, value_name = "FOLDER", conflicts_with = "metric")]
        knowledge: Option<String>,
        /// ID of an SLO that must not be missed.
        #[arg(long, value_name = "SLO")]
        metric: Option<String>,
        /// Exit code that counts as a pass.
        #[arg(long, default_value_t = 0)]
        expect: i32,
        /// Time limit.
        #[arg(long, default_value = "10m")]
        timeout: String,
        /// Report it, but do not require it.
        #[arg(long)]
        optional: bool,
    },
    /// Run a goal's checks in this worktree and record the results.
    Run {
        /// Goal.
        goal: String,
        /// Run only this check (repeatable).
        #[arg(long, value_name = "CHECK")]
        only: Vec<String>,
    },
    /// Answer a manual check. Person only.
    Pass {
        /// Goal.
        goal: String,
        /// Check.
        check: String,
    },
    /// Show a goal's checks and what their results mean now.
    List {
        /// Goal.
        goal: String,
    },
}
/// Knowledge.
#[derive(Debug, Subcommand)]
pub enum KnowledgeCmd {
    /// Create a bundle, or use the one that is there, and add the setting.
    Init {
        /// Folder in this repository. Default: knowledge.
        dir: Option<PathBuf>,
    },
    /// Show how much is known, and what is waiting to be written and why.
    Status,
}
/// Conflicts.
#[derive(Debug, Subcommand)]
pub enum ConflictCmd {
    /// List the conflicts with what was last fetched.
    List,
    /// Choose a side. The next sync applies it.
    Resolve {
        /// Item, or row key.
        id: String,
        /// Keep this clone's version.
        #[arg(long, required_unless_present = "theirs", conflicts_with = "theirs")]
        ours: bool,
        /// Keep the remote's version.
        #[arg(long)]
        theirs: bool,
    },
}
/// Imports.
#[derive(Debug, Subcommand)]
pub enum ImportCmd {
    /// Import beads JSONL, from `bd export`. Importing again updates.
    Beads {
        /// The file, or - for stdin.
        file: PathBuf,
    },
    /// Restore a complete `asd export` into a project with no work yet, all or nothing. This
    /// moves work between the DoltLite and SQLite builds, or back from a backup.
    Jsonl {
        /// The file, or - for stdin.
        file: PathBuf,
    },
}
/// Export format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ExportFormat {
    /// Every record. `asd doctor --fix` can restore it.
    Jsonl,
    /// Issues for `bd import`.
    Beads,
    /// Work as RDF, in the asd ontology.
    Turtle,
}
/// Service levels.
#[derive(Debug, Subcommand)]
pub enum LevelsCmd {
    /// Print an example with comments, or write it to a new file.
    New {
        /// File to create.
        file: Option<PathBuf>,
    },
    /// Set the service levels in a file, after showing what changes. Person only.
    Apply {
        /// TOML file.
        file: PathBuf,
    },
    /// Drop a service level. Person only.
    Remove {
        /// Its ID, such as p1-fix-time.
        id: String,
    },
}
/// Metrics.
#[derive(Debug, Subcommand)]
pub enum MetricsCmd {
    /// Print every metric.
    Show {
        /// How to print them.
        #[arg(long, value_enum, default_value = "plain")]
        format: MetricsFormat,
    },
    /// Send metrics and new spans to an OpenTelemetry collector, once.
    Push,
}
/// Metrics format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum MetricsFormat {
    /// A table at a terminal, JSON otherwise.
    Plain,
    /// OpenTelemetry's JSON.
    Otlp,
    /// Prometheus's text format.
    Prometheus,
}
/// What an agent is about to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Mode {
    /// Do the work: rules, current claim, checks and notes.
    Build,
    /// Plan the work: how to write a plan file, and what is planned already.
    Plan,
}
/// Coding agents asd knows how to set up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Harness {
    Pi,
    ClaudeCode,
    Codex,
    Cursor,
    /// Anything else that speaks MCP.
    Generic,
}
/// Kind filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum KindArg {
    Campaign,
    Mission,
    Goal,
    Task,
    Bug,
}
/// State filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "snake_case")]
pub enum StateArg {
    Draft,
    Open,
    InProgress,
    Waiting,
    Closed,
    Cancelled,
}

/// Commands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print the version and storage engine.
    Version,
    /// Explain how asd works, or one topic or command, with examples.
    Guide {
        /// Topic or command, such as checks or check run. Default: list them.
        name: Vec<String>,
    },
    /// Describe every command, flag and exit code as JSON.
    Schema {
        /// One command, such as check run.
        command: Vec<String>,
    },
    /// Create a project in this repository.
    Init {
        /// Join or start sharing with this remote (file:// or https://).
        #[arg(long, value_name = "URL")]
        remote: Option<String>,
    },
    /// Why: an intent and an end state.
    #[command(subcommand)]
    Campaign(Make),
    /// What: a deliverable.
    #[command(subcommand)]
    Mission(Make),
    /// What must be true, proved by checks.
    #[command(subcommand)]
    Goal(MakeGoal),
    /// What an agent does next.
    #[command(subcommand)]
    Task(Make),
    /// What is broken.
    #[command(subcommand)]
    Bug(MakeBug),
    /// Plan files: a whole plan in one TOML, YAML or JSON file.
    #[command(subcommand)]
    Plan(PlanCmd),
    /// Dependencies between items.
    #[command(subcommand)]
    Dep(DepCmd),
    /// Change an item's fields.
    Edit {
        /// Item.
        id: String,
        /// New title.
        #[arg(long)]
        title: Option<String>,
        /// New Markdown body. It replaces the old one.
        #[arg(long)]
        body: Option<String>,
        /// 0 (critical) to 4 (backlog).
        #[arg(long, value_parser = priority())]
        priority: Option<i64>,
        /// P0 to P4.
        #[arg(long)]
        severity: Option<String>,
        /// New owner.
        #[arg(long)]
        owner: Option<String>,
    },
    /// Open a drafted plan and trust its checks on this machine. Person only.
    Approve {
        /// Campaign, mission or goal. Everything drafted below it opens too.
        id: String,
    },
    /// Accept a finished mission or campaign. Person only.
    Accept {
        /// Mission or campaign.
        id: String,
    },
    /// Show one item with its checks, links and history.
    Show {
        /// Item.
        id: String,
    },
    /// List items.
    List {
        /// Only this kind.
        #[arg(long)]
        kind: Option<KindArg>,
        /// Only this state.
        #[arg(long)]
        state: Option<StateArg>,
        /// Only this item and what is below it.
        #[arg(long, value_name = "ID")]
        under: Option<String>,
    },
    /// Show progress, live claims and what needs a person.
    Status {
        /// Only this item and what is below it.
        id: Option<String>,
    },
    /// Print what an agent needs to know: rules, current work, checks and notes.
    Prime {
        /// What the agent is about to do.
        #[arg(long, value_enum, default_value = "build")]
        mode: Mode,
        /// Goal to describe. Default: the goal of this actor's claim.
        #[arg(long, value_name = "ID")]
        goal: Option<String>,
        /// Also look up what the project knows about this, such as the person's request.
        #[arg(long, value_name = "TEXT")]
        about: Option<String>,
        /// Leave out what the project knows.
        #[arg(long)]
        no_knowledge: bool,
        /// Rough limit in tokens (4 bytes each).
        #[arg(long, default_value_t = 2000)]
        budget: usize,
    },
    /// List work that can be claimed, best first.
    Ready {
        /// At most this many.
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Claim an item, or the best ready one.
    Claim {
        /// Task or bug.
        id: Option<String>,
        /// How long the claim lasts, such as 15m.
        #[arg(long)]
        ttl: Option<String>,
        /// Claim it even though you already hold other work. Without this, asking again returns
        /// what you hold.
        #[arg(long)]
        another: bool,
    },
    /// Extend a claim.
    Renew {
        /// Item.
        id: String,
        /// How long from now, such as 1h. Default: the project's claim_ttl.
        #[arg(long)]
        ttl: Option<String>,
        #[command(flatten)]
        token: Token,
    },
    /// Give up a claim.
    Release {
        /// Item.
        id: String,
        #[command(flatten)]
        token: Token,
        /// Take it from whoever holds it. Person only.
        #[arg(long)]
        force: bool,
    },
    /// Add a progress note.
    Note {
        /// Item.
        id: String,
        /// The note, or - for stdin.
        note: String,
    },
    /// Lead time, bug rates, tokens and cost, calculated from the log. Alone, it shows them.
    Metrics {
        /// Show them or send them.
        #[command(subcommand)]
        command: Option<MetricsCmd>,
    },
    /// Show each target (SLO), how much of its error budget is left, and what missed it.
    Slo,
    /// Show each promise (SLA), the bugs it covers, and when they are due.
    Sla,
    /// Service levels: targets and promises, set by a person.
    #[command(subcommand)]
    Levels(LevelsCmd),
    /// Record the tokens a model used on an item.
    Usage {
        /// Item.
        id: String,
        /// The model's name.
        #[arg(long)]
        model: String,
        /// Tokens read, without those from a cache.
        #[arg(long, default_value_t = 0)]
        input: u32,
        /// Tokens written.
        #[arg(long, default_value_t = 0)]
        output: u32,
        /// Tokens read from a cache.
        #[arg(long, default_value_t = 0)]
        cache_read: u32,
        /// Tokens put in a cache.
        #[arg(long, default_value_t = 0)]
        cache_write: u32,
        /// What it cost in US dollars, if known.
        #[arg(long, value_name = "USD")]
        cost: Option<f64>,
    },
    /// Pause an item that needs something from outside.
    Wait {
        /// Task, bug or mission.
        id: String,
        /// What it is waiting for.
        #[arg(long)]
        reason: String,
        #[command(flatten)]
        token: Token,
    },
    /// Continue a paused item.
    Resume {
        /// Item.
        id: String,
    },
    /// Drop an item.
    Cancel {
        /// Item.
        id: String,
        /// Why.
        #[arg(long)]
        reason: String,
        #[command(flatten)]
        token: Token,
    },
    /// Open a finished item again.
    Reopen {
        /// Item.
        id: String,
        /// Why.
        #[arg(long)]
        reason: String,
    },
    /// Close a claimed task or bug, or a goal whose checks passed on this commit.
    Close {
        /// Task, bug or goal.
        id: String,
        /// What was done and how it was verified. Required for bugs.
        #[arg(long)]
        evidence: Option<String>,
        /// Something the next agent needs and the code does not say. The first line is the claim,
        /// and the rest explains it.
        #[arg(long, value_name = "TEXT")]
        learned: Option<String>,
        #[command(flatten)]
        token: Token,
    },
    /// Record something learned from an item, without closing it.
    Learn {
        /// Item it came from.
        id: String,
        /// The first line is the claim, and the rest explains it. - for stdin.
        lesson: String,
        /// What it is about, as namespace/id (repeatable).
        #[arg(long, value_name = "REF")]
        about: Vec<String>,
        /// What it contradicts, as namespace/id. A person settles it in akb.
        #[arg(long, value_name = "REF")]
        contradicts: Option<String>,
        /// Even if there is already a lesson much like it.
        #[arg(long)]
        anyway: bool,
    },
    /// What the project knows, in an akb bundle.
    #[command(subcommand)]
    Knowledge(KnowledgeCmd),
    /// Goal checks.
    #[command(subcommand)]
    Check(CheckCmd),
    /// Fetch, merge and push shared work.
    Sync {
        /// Set the remote first (file:// or https://).
        #[arg(long, value_name = "URL")]
        remote: Option<String>,
    },
    /// Changes that need a decision before syncing.
    #[command(subcommand)]
    Conflict(ConflictCmd),
    /// Bring work in.
    #[command(subcommand)]
    Import(ImportCmd),
    /// Ask about live work and knowledge together, in SPARQL.
    Query {
        /// SELECT, ASK or CONSTRUCT, or - for stdin. asd:, okf:, prov: and dcterms: need no PREFIX.
        sparql: String,
    },
    /// Write work out: every record, issues for beads, or RDF.
    Export {
        /// What to write.
        #[arg(long, value_enum, default_value = "jsonl")]
        format: ExportFormat,
        /// File to write. Default: stdout.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
    },
    /// Show what to add to a coding agent's configuration.
    Setup {
        /// The agent.
        #[arg(value_enum)]
        harness: Harness,
        /// Add it. Only for pi, and only to this project.
        #[arg(long)]
        write: bool,
    },
    /// Serve the tools for coding agents over MCP, on stdin and stdout.
    Mcp {
        /// Offer only the tools that change nothing.
        #[arg(long)]
        read_only: bool,
        /// Project to serve. Default: the current folder.
        #[arg(long, value_name = "FOLDER")]
        project: Option<PathBuf>,
    },
    /// Find problems, and repair them with --fix.
    Doctor {
        /// Repair what can be repaired. Damaged files are kept beside the new ones.
        #[arg(long)]
        fix: bool,
    },
}

/// A claim's token.
#[derive(Debug, Args)]
pub struct Token {
    /// Token from `asd claim`. Default: this actor's live claim.
    #[arg(
        long = "token",
        env = "ASD_TOKEN",
        value_name = "TOKEN",
        hide_env_values = true
    )]
    pub value: Option<String>,
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_definition_is_consistent() {
        use clap::CommandFactory;
        let c = super::Cli::command();
        c.clone().debug_assert();
        // An argument that shares a global's name makes clap panic when it is used.
        fn walk(c: &clap::Command, globals: &[String]) {
            for s in c.get_subcommands() {
                for a in s.get_arguments() {
                    let id = a.get_id().to_string();
                    assert!(!globals.contains(&id), "{} {id}", s.get_name());
                }
                walk(s, globals);
            }
        }
        walk(&c, &["actor", "json", "text"].map(String::from));
    }
}
