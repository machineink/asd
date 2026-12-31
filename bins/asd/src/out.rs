//! Output helpers: JSON on stdout (or text for a terminal), diagnostics on stderr, envelopes for
//! errors. Same shape as akb.

use asd_check::CheckError;
use asd_store::StoreError;
use serde_json::{Value, json};
use std::io::IsTerminal;
use std::sync::OnceLock;

/// Result type for commands. `Ok(code)` is the exit status.
pub type CmdResult = Result<i32, Fail>;

/// Stable exit codes. 0 to 4 match akb.
pub mod exit {
    pub const OK: i32 = 0;
    pub const VALIDATION: i32 = 1;
    pub const IO: i32 = 2;
    pub const INTERNAL: i32 = 3;
    pub const USAGE: i32 = 4;
    pub const CONFLICT: i32 = 5;
    pub const CHECK: i32 = 6;
}

/// Exit code documentation, in stable order.
pub const EXIT_CODES: [(i32, &str); 7] = [
    (exit::OK, "success"),
    (
        exit::VALIDATION,
        "a rule was broken, something was not found, or a person is needed",
    ),
    (exit::IO, "filesystem or database error"),
    (exit::INTERNAL, "internal error (unexpected)"),
    (
        exit::USAGE,
        "usage error (missing args, unknown command or flag)",
    ),
    (
        exit::CONFLICT,
        "conflict: the claim is not yours, or sync needs a decision",
    ),
    (exit::CHECK, "a check ran and did not pass"),
];

/// A structured error.
#[derive(Debug)]
pub struct Fail {
    pub exit: i32,
    pub reason: &'static str,
    pub message: String,
    pub hint: Option<String>,
    /// Extra data, such as the conflicts found.
    pub details: Option<Box<Value>>,
}

impl Fail {
    pub fn new(exit: i32, reason: &'static str, message: impl Into<String>) -> Self {
        Self {
            exit,
            reason,
            message: message.into(),
            hint: None,
            details: None,
        }
    }
    pub fn usage(message: impl Into<String>) -> Self {
        Self::new(exit::USAGE, "usageError", message)
    }
    pub fn rule(message: impl Into<String>) -> Self {
        Self::new(exit::VALIDATION, "validationError", message)
    }
    pub fn io(message: impl Into<String>) -> Self {
        Self::new(exit::IO, "ioError", message)
    }
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
    fn kind(&self) -> (&'static str, u16) {
        match self.exit {
            exit::VALIDATION => ("validation", 400),
            exit::IO => ("io", 500),
            exit::USAGE => ("usage", 400),
            exit::CONFLICT => ("conflict", 409),
            exit::CHECK => ("check", 422),
            _ => ("internal", 500),
        }
    }
}

impl From<StoreError> for Fail {
    fn from(e: StoreError) -> Self {
        let m = e.to_string();
        match e {
            StoreError::Sql(s) if s.contains("is locked") => Fail::new(exit::IO, "busy", m)
                .hint("another process is writing; try the same command again"),
            StoreError::Sql(_) => Fail::new(exit::IO, "databaseError", m).hint("run asd doctor"),
            StoreError::OtherEngine(_) => Fail::new(exit::IO, "otherEngine", m)
                .hint("nothing is damaged; use the asd that made this project"),
            StoreError::NewerSchema { .. } => Fail::new(exit::IO, "newerSchema", m),
            StoreError::Corrupt(_) => {
                Fail::new(exit::INTERNAL, "corruptData", m).hint("run asd doctor")
            }
            StoreError::NotFound(_) => Fail::new(exit::VALIDATION, "notFound", m),
            StoreError::Illegal(_) => Fail::new(exit::VALIDATION, "illegalState", m),
            StoreError::Rule(_) => Fail::rule(m),
            StoreError::PersonOnly(_) => Fail::new(exit::VALIDATION, "personOnly", m)
                .hint("ask a person to do this in a terminal"),
            StoreError::Secret { .. } => Fail::new(exit::VALIDATION, "secretFound", m)
                .hint("remove the secret and say where it is kept instead"),
            StoreError::ClaimLost(_) => Fail::new(exit::CONFLICT, "claimLost", m)
                .hint("someone else may hold this now; run asd ready"),
            StoreError::Conflicts(c) => {
                let mut f = Fail::new(exit::CONFLICT, "syncConflict", m).hint(
                    "choose with asd conflict resolve ID --ours or --theirs, then sync again",
                );
                f.details = Some(Box::new(json!(c)));
                f
            }
        }
    }
}
impl From<CheckError> for Fail {
    fn from(e: CheckError) -> Self {
        let m = e.to_string();
        match e {
            CheckError::NotApproved(_) => Fail::new(exit::VALIDATION, "checkNotApproved", m)
                .hint("a person reviews and trusts it with asd approve"),
            CheckError::Empty => Fail::rule(m),
            CheckError::Start(..) => Fail::new(exit::IO, "checkDidNotStart", m),
        }
    }
}

static AS_TEXT: OnceLock<bool> = OnceLock::new();
/// Decide the format once: flags win, then a terminal gets text.
pub fn choose(json: bool, text: bool) {
    let _ = AS_TEXT.set(text || (!json && std::io::stdout().is_terminal()));
}
fn as_text() -> bool {
    *AS_TEXT.get().unwrap_or(&false)
}

/// Remove control characters, so stored text cannot move the cursor or forge a prompt.
pub fn clean(s: &str) -> String {
    s.chars()
        .map(|c| {
            let bidi = matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
            if (c.is_control() && c != '\n' && c != '\t') || bidi {
                '\u{fffd}'
            } else {
                c
            }
        })
        .collect()
}
/// One line of stored text for a table or prompt.
pub fn line(s: &str) -> String {
    clean(s).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Print a value as indented JSON, or as text for a person.
pub fn emit(v: &Value, text: impl FnOnce() -> String) -> CmdResult {
    let s = if as_text() {
        text()
    } else {
        serde_json::to_string_pretty(v)
            .map_err(|e| Fail::new(exit::INTERNAL, "internalError", e.to_string()))?
    };
    print(&s)
}
/// Print raw text. A closed pipe is not an error.
pub fn print(s: &str) -> CmdResult {
    use std::io::Write;
    let mut o = std::io::stdout().lock();
    let r = o
        .write_all(s.trim_end().as_bytes())
        .and_then(|()| o.write_all(b"\n"));
    match r {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => Err(Fail::io(e.to_string())),
        _ => Ok(exit::OK),
    }
}

/// Print an error envelope on stdout and a one-line diagnostic on stderr; return the exit code.
pub fn fail(e: &Fail) -> i32 {
    let (kind, code) = e.kind();
    let mut inner = json!({"kind": kind, "code": code, "reason": e.reason, "message": e.message});
    if let Some(h) = &e.hint {
        inner["hint"] = json!(h);
    }
    if let Some(d) = &e.details {
        inner["details"] = (**d).clone();
    }
    if !as_text() {
        let _ = print(&serde_json::to_string_pretty(&json!({"error": inner})).unwrap_or_default());
    }
    eprintln!("error[{kind}]: {}", clean(&e.message));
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
    e.exit
}
