//! `asd`: agentic software delivery from the command line.

mod check;
mod cli;
mod doctor;
mod guide;
mod manifest;
mod out;
mod person;
mod plan;
mod prime;
mod project;
mod schema;
mod share;
mod view;
mod work;

use crate::cli::{
    CheckCmd, Cli, Command, ConflictCmd, DepCmd, ImportCmd, KindArg, Make, MakeBug, MakeGoal, Mode,
    PlanCmd, StateArg,
};
use crate::out::{CmdResult, Fail, emit, exit};
use crate::plan::Extra;
use crate::project::{Project, now};
use asd_core::{
    model::Kind,
    state::{Action, State},
};
use asd_store::Edit;
use clap::{CommandFactory, Parser};
use serde_json::json;

fn main() {
    let cli = match Cli::try_parse() {
        Ok(c) => c,
        Err(e) => {
            use clap::error::ErrorKind;
            if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) {
                let _ = e.print();
                std::process::exit(exit::OK);
            }
            let msg = e.to_string();
            let first = msg
                .split("\n\nUsage")
                .next()
                .unwrap_or("usage error")
                .trim_start_matches("error: ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let f = Fail::usage(first).hint(guide::hint(std::env::args().skip(1)));
            std::process::exit(out::fail(&f));
        }
    };
    out::choose(cli.json, cli.text);
    asd_check::stop_checks_on_signal();
    let code = run(cli).unwrap_or_else(|e| out::fail(&e));
    std::process::exit(code);
}

fn kind(k: KindArg) -> Kind {
    match k {
        KindArg::Campaign => Kind::Campaign,
        KindArg::Mission => Kind::Mission,
        KindArg::Goal => Kind::Goal,
        KindArg::Task => Kind::Task,
        KindArg::Bug => Kind::Bug,
    }
}
fn state(s: StateArg) -> State {
    match s {
        StateArg::Draft => State::Draft,
        StateArg::Open => State::Open,
        StateArg::InProgress => State::InProgress,
        StateArg::Waiting => State::Waiting,
        StateArg::Closed => State::Closed,
        StateArg::Cancelled => State::Cancelled,
    }
}

fn run(cli: Cli) -> CmdResult {
    let Some(cmd) = cli.command else {
        let _ = Cli::command().print_help();
        return Ok(exit::OK);
    };
    let here = std::env::current_dir().map_err(|e| Fail::io(format!("current directory: {e}")))?;
    let engine = if cfg!(feature = "doltlite") {
        "doltlite"
    } else {
        "sqlite"
    };
    // Commands that work without an open project.
    match &cmd {
        Command::Version => {
            let v = env!("CARGO_PKG_VERSION");
            return emit(
                &json!({"name": "asd", "version": v, "engine": engine}),
                || format!("asd {v} ({engine})"),
            );
        }
        Command::Guide { name } => return guide::guide(name, cli.json),
        Command::Schema { command } => {
            let v = match command.as_slice() {
                [] => schema::root(),
                n => {
                    let n = n.join(" ");
                    schema::find(&n).ok_or_else(|| Fail::usage(format!("unknown command {n:?}")))?
                }
            };
            return out::print(&serde_json::to_string_pretty(&v).unwrap_or_default());
        }
        Command::Plan(PlanCmd::New { file }) => return plan::template(file.as_deref()),
        Command::Plan(PlanCmd::Schema) => {
            let v = manifest::Manifest::schema();
            return out::print(&serde_json::to_string_pretty(&v).unwrap_or_default());
        }
        Command::Init { remote } => return plan::init(&here, remote.as_deref()),
        Command::Doctor { fix } => return doctor::doctor(&here, *fix),
        _ => {}
    }
    let p = Project::open(&here, cli.actor.as_deref())?;
    let make = |k, Make::New(n): Make| plan::create(&p, k, n, Extra::default());
    match cmd {
        Command::Version
        | Command::Guide { .. }
        | Command::Schema { .. }
        | Command::Init { .. }
        | Command::Doctor { .. } => Ok(exit::OK),
        Command::Campaign(m) => make(Kind::Campaign, m),
        Command::Mission(m) => make(Kind::Mission, m),
        Command::Task(m) => make(Kind::Task, m),
        Command::Goal(MakeGoal::New {
            new,
            check,
            manual_check,
        }) => {
            let x = Extra {
                checks: check,
                manual: manual_check,
                ..Default::default()
            };
            plan::create(&p, Kind::Goal, new, x)
        }
        Command::Bug(MakeBug::New {
            new,
            severity,
            caused_by,
        }) => {
            let x = Extra {
                severity: Some(severity),
                caused_by,
                ..Default::default()
            };
            plan::create(&p, Kind::Bug, new, x)
        }
        Command::Plan(c) => match c {
            PlanCmd::New { .. } | PlanCmd::Schema => Ok(exit::OK),
            PlanCmd::Diff { file } => plan::apply(&p, &file, true),
            PlanCmd::Apply { file } => plan::apply(&p, &file, false),
            PlanCmd::Export { id, out } => plan::export(&p, &id, out.as_deref()),
        },
        Command::Dep(DepCmd::Add { blocker, blocks }) => {
            p.store.add_block(&blocker, &blocks, now(), &p.actor)?;
            p.tidy();
            emit(&json!({"blocker": blocker, "blocks": blocks}), || {
                format!("{blocks} now waits for {blocker}")
            })
        }
        Command::Edit {
            id,
            title,
            body,
            priority,
            severity,
            owner,
        } => plan::edit(
            &p,
            &id,
            &Edit {
                title,
                body,
                priority,
                severity,
                owner,
            },
        ),
        Command::Approve { id } => plan::approve(&p, &id),
        Command::Accept { id } => plan::accept(&p, &id),
        Command::Show { id } => view::show(&p, &id),
        Command::List {
            kind: k,
            state: s,
            under,
        } => view::list(&p, k.map(kind), s.map(state), under.as_deref()),
        Command::Status { id } => view::status(&p, id.as_deref()),
        Command::Prime { mode, goal, budget } => match mode {
            Mode::Build => prime::prime(&p, goal.as_deref(), budget),
            Mode::Plan => prime::planning(&p, budget),
        },
        Command::Ready { limit } => view::ready(&p, limit),
        Command::Claim { id, ttl } => work::claim(&p, id.as_deref(), ttl.as_deref()),
        Command::Renew { id, ttl, token } => work::renew(&p, &id, token.value, ttl.as_deref()),
        Command::Release { id, token, force } => work::release(&p, &id, token.value, force),
        Command::Note { id, note } => work::note(&p, &id, &note),
        Command::Wait { id, reason, token } => {
            work::with_reason(&p, &id, Action::Wait, &reason, token.value)
        }
        Command::Resume { id } => work::resume(&p, &id),
        Command::Cancel { id, reason, token } => {
            work::with_reason(&p, &id, Action::Cancel, &reason, token.value)
        }
        Command::Reopen { id, reason } => work::with_reason(&p, &id, Action::Reopen, &reason, None),
        Command::Close {
            id,
            evidence,
            token,
        } => work::close(&p, &id, evidence.as_deref(), token.value),
        Command::Check(c) => match c {
            CheckCmd::Add {
                goal,
                command,
                manual,
                expect,
                timeout,
                optional,
            } => check::add(
                &p,
                &goal,
                command.as_deref(),
                manual,
                expect,
                &timeout,
                optional,
            ),
            CheckCmd::Run { goal, only } => check::run(&p, &goal, &only),
            CheckCmd::Pass { goal, check } => check::pass(&p, &goal, &check),
            CheckCmd::List { goal } => check::list(&p, &goal),
        },
        Command::Sync { remote } => share::sync(p, remote.as_deref()),
        Command::Conflict(ConflictCmd::List) => share::conflicts(&p),
        Command::Conflict(ConflictCmd::Resolve { id, ours, .. }) => share::resolve(&p, &id, ours),
        Command::Import(ImportCmd::Beads { file }) => share::import_beads(&p, &file),
        Command::Export { format, out } => share::export(&p, format, out.as_deref()),
    }
}
