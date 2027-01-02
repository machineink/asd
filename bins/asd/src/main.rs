//! `asd`: agentic software delivery from the command line.

mod cli;
mod guide;
mod out;
mod person;
mod schema;
mod setup;

use crate::cli::{
    CheckCmd, Cli, Command, ConflictCmd, DepCmd, ExportFormat, ImportCmd, KindArg, KnowledgeCmd,
    LevelsCmd, Make, MakeBug, MakeGoal, MetricsCmd, MetricsFormat, Mode, NewArgs, PlanCmd,
    StateArg,
};
use asd_core::{
    model::Kind,
    state::{Action, State},
};
use asd_ops::{
    Fail, Out, Project, Reply, check, doctor, emit, exit, graph, learn, levels, manifest, metrics,
    plan::{self, Extra},
    prime,
    project::now,
    share, view, work,
};
use asd_store::{Edit, Usage};
use clap::{CommandFactory, Parser};
use serde_json::json;
use std::{io::Read, path::Path, sync::atomic::AtomicBool};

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
            std::process::exit(out::show(Err(f)));
        }
    };
    out::choose(cli.json, cli.text);
    asd_check::stop_checks_on_signal();
    std::process::exit(out::show(run(cli)));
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

impl From<NewArgs> for plan::New {
    fn from(n: NewArgs) -> Self {
        plan::New {
            title: n.title,
            parent: n.parent,
            body: n.body,
            priority: n.priority,
            owner: n.owner,
            blocked_by: n.blocked_by,
        }
    }
}
/// Everything on stdin, up to a limit no real input reaches.
fn stdin() -> Result<String, Fail> {
    let mut text = String::new();
    std::io::stdin()
        .take(16 << 20)
        .read_to_string(&mut text)
        .map_err(|e| Fail::io(format!("stdin: {e}")))?;
    Ok(text)
}
fn plan_file(file: &Path) -> Result<manifest::Manifest, Fail> {
    if file == Path::new("-") {
        plan::parse(&stdin()?)
    } else {
        plan::read(file)
    }
}
fn json_text(v: &serde_json::Value) -> Out {
    Ok(Reply::raw(
        serde_json::to_string_pretty(v).unwrap_or_default(),
    ))
}

/// Serve MCP until the client leaves. Without a name the server makes one up, so that two servers
/// never share claims.
fn mcp(dir: &Path, actor: Option<&str>, read_only: bool) -> Out {
    let made_up = || -> Result<String, Fail> {
        let n = getrandom::u32().map_err(|e| Fail::io(format!("random source: {e}")))?;
        Ok(format!("agent:mcp-{n:08x}"))
    };
    let actor = match actor {
        Some(a) => a.to_string(),
        None => made_up()?,
    };
    let tools = asd_mcp::Toolbox::new(dir.to_path_buf(), &actor, read_only, guide::pages())?;
    asd_mcp::serve_stdio(tools)?;
    Ok(Reply::none())
}

fn run(cli: Cli) -> Out {
    let Some(cmd) = cli.command else {
        return Ok(Reply::raw(Cli::command().render_help().to_string()));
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
        Command::Guide { name } => return guide::guide(name),
        Command::Schema { command } => {
            let v = match command.as_slice() {
                [] => schema::root(),
                n => {
                    let n = n.join(" ");
                    schema::find(&n).ok_or_else(|| Fail::usage(format!("unknown command {n:?}")))?
                }
            };
            return json_text(&v);
        }
        Command::Plan(PlanCmd::New { file, format }) => {
            let f = plan::format_for(format.as_deref(), file.as_deref())?;
            return plan::template(file.as_deref(), f);
        }
        Command::Plan(PlanCmd::Schema) => {
            let v = manifest::Manifest::schema();
            return json_text(&v);
        }
        Command::Levels(LevelsCmd::New { file }) => return levels::template(file.as_deref()),
        Command::Init { remote } => return plan::init(&here, remote.as_deref()),
        Command::Doctor { fix } => return doctor::doctor(&here, *fix),
        Command::Setup { harness, write } => return setup::setup(&here, *harness, *write),
        Command::Mcp { read_only, project } => {
            let dir = project.clone().unwrap_or(here);
            return mcp(&dir, cli.actor.as_deref(), *read_only);
        }
        _ => {}
    }
    let p = Project::open(&here, person::actor(cli.actor.as_deref(), &here)?)?;
    let make = |k, Make::New(n): Make| plan::create(&p, k, n.into(), Extra::default());
    match cmd {
        // Handled above.
        Command::Version
        | Command::Guide { .. }
        | Command::Schema { .. }
        | Command::Init { .. }
        | Command::Doctor { .. }
        | Command::Setup { .. }
        | Command::Mcp { .. } => Ok(Reply::none()),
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
            plan::create(&p, Kind::Goal, new.into(), x)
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
            plan::create(&p, Kind::Bug, new.into(), x)
        }
        Command::Plan(c) => match c {
            PlanCmd::New { .. } | PlanCmd::Schema => Ok(Reply::none()),
            PlanCmd::Diff { file } => plan::apply(&p, &plan_file(&file)?, true),
            PlanCmd::Apply { file } => plan::apply(&p, &plan_file(&file)?, false),
            PlanCmd::Export { id, out, format } => {
                let f = plan::format_for(format.as_deref(), out.as_deref())?;
                plan::export(&p, &id, out.as_deref(), f)
            }
        },
        Command::Dep(DepCmd::Remove { blocker, blocks }) => {
            p.store.remove_block(&blocker, &blocks, now(), &p.actor)?;
            p.tidy();
            emit(
                &json!({"blocker": blocker, "blocks": blocks, "removed": true}),
                || format!("{blocks} no longer waits for {blocker}"),
            )
        }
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
        Command::Approve { id } => person::approve(&p, &id),
        Command::Accept { id } => person::accept(&p, &id),
        Command::Show { id } => view::show(&p, &id),
        Command::List {
            kind: k,
            state: s,
            under,
        } => view::list(&p, k.map(kind), s.map(state), under.as_deref()),
        Command::Status { id } => view::status(&p, id.as_deref()),
        Command::Prime {
            mode,
            goal,
            about,
            no_knowledge,
            budget,
        } => {
            let text = about.as_deref();
            match mode {
                Mode::Build => {
                    let about = prime::About { text, no_knowledge };
                    prime::prime(&p, goal.as_deref(), about, budget)
                }
                Mode::Plan => prime::planning(&p, text.filter(|_| !no_knowledge), budget),
            }
        }
        Command::Ready { limit } => view::ready(&p, limit),
        Command::Claim { id, ttl, another } => {
            work::claim(&p, id.as_deref(), ttl.as_deref(), another)
        }
        Command::Renew { id, ttl, token } => work::renew(&p, &id, token.value, ttl.as_deref()),
        Command::Release {
            id, force: true, ..
        } => person::force_release(&p, &id),
        Command::Release { id, token, .. } => work::release(&p, &id, token.value),
        Command::Note { id, note } if note == "-" => work::note(&p, &id, stdin()?.trim_end()),
        Command::Note { id, note } => work::note(&p, &id, &note),
        Command::Metrics { command } => match command {
            None => metrics::show(&p, metrics::Format::Plain),
            Some(MetricsCmd::Show { format }) => {
                let f = match format {
                    MetricsFormat::Plain => metrics::Format::Plain,
                    MetricsFormat::Otlp => metrics::Format::Otlp,
                    MetricsFormat::Prometheus => metrics::Format::Prometheus,
                };
                metrics::show(&p, f)
            }
            Some(MetricsCmd::Push) => metrics::push(&p),
        },
        Command::Slo => levels::slo(&p),
        Command::Sla => levels::sla(&p),
        Command::Levels(c) => match c {
            LevelsCmd::New { .. } => Ok(Reply::none()),
            LevelsCmd::Apply { file } => person::apply_levels(&p, &file),
            LevelsCmd::Remove { id } => person::remove_level(&p, &id),
        },
        Command::Usage {
            id,
            model,
            input,
            output,
            cache_read,
            cache_write,
            cost,
        } => {
            let u = Usage {
                model,
                input,
                output,
                cache_read,
                cache_write,
                cost_usd: cost,
            };
            work::usage(&p, &id, &u)
        }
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
            learned,
            token,
        } => work::close(
            &p,
            &id,
            evidence.as_deref(),
            token.value,
            learned.as_deref(),
        ),
        Command::Learn {
            id,
            lesson,
            about,
            contradicts,
            anyway,
        } => {
            let text = if lesson == "-" { stdin()? } else { lesson };
            let x = learn::Learn {
                text,
                about,
                contradicts,
                anyway,
            };
            learn::learn(&p, &id, x)
        }
        Command::Knowledge(KnowledgeCmd::Init { dir }) => learn::init(&p, dir.as_deref()),
        Command::Knowledge(KnowledgeCmd::Status) => learn::status(&p),
        Command::Check(c) => match c {
            CheckCmd::Add {
                goal,
                command,
                manual,
                knowledge,
                metric,
                expect,
                timeout,
                optional,
            } => {
                let what = match (command, manual, knowledge, metric) {
                    (Some(line), ..) => check::What::Command {
                        line,
                        expect,
                        timeout,
                    },
                    (_, Some(q), ..) => check::What::Manual(q),
                    (_, _, Some(k), _) => check::What::Knowledge(k),
                    (.., Some(m)) => check::What::Metric(m),
                    _ => {
                        return Err(Fail::usage(
                            "give --command, --manual, --knowledge or --metric",
                        ));
                    }
                };
                check::add(&p, &goal, what, optional)
            }
            CheckCmd::Run { goal, only } => check::run(&p, &goal, &only, &AtomicBool::new(false)),
            CheckCmd::Pass { goal, check } => person::pass(&p, &goal, &check),
            CheckCmd::List { goal } => check::list(&p, &goal),
        },
        Command::Sync { remote } => share::sync(p, remote.as_deref()),
        Command::Conflict(ConflictCmd::List) => share::conflicts(&p),
        Command::Conflict(ConflictCmd::Resolve { id, ours, .. }) => share::resolve(&p, &id, ours),
        Command::Import(ImportCmd::Jsonl { file }) if file == Path::new("-") => {
            share::import_jsonl(&p, std::io::stdin().lock())
        }
        Command::Import(ImportCmd::Jsonl { file }) => {
            let f = std::fs::File::open(&file)
                .map_err(|e| Fail::io(format!("{}: {e}", file.display())))?;
            share::import_jsonl(&p, std::io::BufReader::new(f))
        }
        Command::Import(ImportCmd::Beads { file }) if file == Path::new("-") => {
            share::import_beads(&p, std::io::stdin().lock())
        }
        Command::Import(ImportCmd::Beads { file }) => {
            let f = std::fs::File::open(&file)
                .map_err(|e| Fail::io(format!("{}: {e}", file.display())))?;
            share::import_beads(&p, std::io::BufReader::new(f))
        }
        Command::Query { sparql } => {
            let text = if sparql == "-" { stdin()? } else { sparql };
            graph::query(&p, &text)
        }
        Command::Export { format, out } => {
            let f = match format {
                ExportFormat::Jsonl => share::Format::Jsonl,
                ExportFormat::Beads => share::Format::Beads,
                ExportFormat::Turtle => share::Format::Turtle,
            };
            share::export(&p, f, out.as_deref())
        }
    }
}
