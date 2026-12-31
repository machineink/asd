//! Printing: JSON on stdout (or text for a terminal), diagnostics on stderr. The only place that
//! writes a result.

use asd_ops::{Fail, Form, Out, clean, exit, line};
use std::io::{IsTerminal, Write};
use std::sync::OnceLock;

/// What the flags asked for, if anything.
#[derive(Clone, Copy, PartialEq)]
enum Asked {
    Json,
    Text,
    Nothing,
}
static ASKED: OnceLock<Asked> = OnceLock::new();
/// Remember the format once.
pub fn choose(json: bool, text: bool) {
    let _ = ASKED.set(match (json, text) {
        (_, true) => Asked::Text,
        (true, _) => Asked::Json,
        _ => Asked::Nothing,
    });
}
fn as_text(form: Form) -> bool {
    match (form, ASKED.get().copied().unwrap_or(Asked::Nothing)) {
        (Form::Raw | Form::Silent, _) | (_, Asked::Text) => true,
        (_, Asked::Json) => false,
        (Form::Reading, _) => true,
        (Form::Either, _) => std::io::stdout().is_terminal(),
    }
}

/// Write a line. A closed pipe is not an error.
fn print(s: &str) -> Result<(), Fail> {
    let mut o = std::io::stdout().lock();
    let r = o
        .write_all(s.trim_end().as_bytes())
        .and_then(|()| o.write_all(b"\n"));
    match r {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => Err(Fail::io(e.to_string())),
        _ => Ok(()),
    }
}
fn pretty(v: &serde_json::Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

/// Print a reply or an error envelope, and return the exit status.
pub fn show(r: Out) -> i32 {
    let r = r.and_then(|r| {
        if r.form == Form::Silent {
            return Ok(r.exit);
        }
        if as_text(r.form) {
            print(&r.text)?;
        } else {
            print(&pretty(&r.json))?;
        }
        Ok(r.exit)
    });
    r.unwrap_or_else(|e| fail(&e))
}

/// The envelope goes to stdout, and a line for a person to stderr.
fn fail(e: &Fail) -> i32 {
    if !as_text(Form::Either) {
        let _ = print(&pretty(&e.envelope()));
    }
    eprintln!("error[{}]: {}", e.kind().0, clean(&e.message));
    for d in e.details.iter().flat_map(|d| d.as_array()).flatten() {
        let show = |k: &str| line(d[k].as_str().unwrap_or("(none)"));
        eprintln!(
            "  {} {}: ours {:?}, theirs {:?}",
            show("id"),
            show("field"),
            show("ours"),
            show("theirs")
        );
    }
    if let Some(h) = &e.hint {
        eprintln!("hint: {h}");
    }
    if e.exit == exit::OK {
        exit::INTERNAL
    } else {
        e.exit
    }
}
