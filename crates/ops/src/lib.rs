//! What each asd command does. Every interface runs this code: the command line, the MCP server
//! and tests. Nothing here prints, reads the terminal or asks a person anything.

pub mod check;
pub mod doctor;
pub mod graph;
pub mod learn;
pub mod levels;
pub mod manifest;
pub mod metrics;
pub mod pages;
pub mod plan;
pub mod prime;
pub mod project;
pub mod share;
pub mod view;
pub mod work;

pub use project::{Project, parse_actor};

use asd_check::CheckError;
use asd_knowledge::KnowledgeError;
use asd_store::StoreError;
use serde_json::{Value, json};

/// How a reply may be shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// Text at a terminal, JSON otherwise.
    Either,
    /// Text unless JSON was asked for, because it is meant to be read.
    Reading,
    /// Always the text: it is a file's content.
    Raw,
    /// Nothing at all.
    Silent,
}

/// What a command has to say.
#[derive(Debug, Clone)]
pub struct Reply {
    pub json: Value,
    pub text: String,
    /// Exit status. A check that failed is still a reply.
    pub exit: i32,
    pub form: Form,
}
/// The result of a command.
pub type Out = Result<Reply, Fail>;

impl Reply {
    pub fn raw(text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            json: json!({"text": text}),
            text,
            exit: exit::OK,
            form: Form::Raw,
        }
    }
    /// Nothing to print.
    pub fn none() -> Self {
        Self {
            json: Value::Null,
            text: String::new(),
            exit: exit::OK,
            form: Form::Silent,
        }
    }
    pub fn reading(json: Value, text: String) -> Self {
        Self {
            json,
            text,
            exit: exit::OK,
            form: Form::Reading,
        }
    }
    pub fn exit(mut self, code: i32) -> Self {
        self.exit = code;
        self
    }
}
/// A reply with both forms.
pub fn emit(json: &Value, text: impl FnOnce() -> String) -> Out {
    Ok(Reply {
        json: json.clone(),
        text: text(),
        exit: exit::OK,
        form: Form::Either,
    })
}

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
    /// A broken rule with its own reason, for one that a program may want to act on.
    pub fn rule_as(reason: &'static str, message: impl Into<String>) -> Self {
        Self::new(exit::VALIDATION, reason, message)
    }
    pub fn io(message: impl Into<String>) -> Self {
        Self::new(exit::IO, "ioError", message)
    }
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
    /// Its kind and code, as in akb.
    /// The kind, and an HTTP status for it. A missing thing is 404 and a busy one 503, the same
    /// on the command line and from asd-server.
    pub fn kind(&self) -> (&'static str, u16) {
        let (kind, code) = self.kind_of_exit();
        match self.reason {
            "notFound" | "noProject" => (kind, 404),
            "busy" => (kind, 503),
            _ => (kind, code),
        }
    }
    fn kind_of_exit(&self) -> (&'static str, u16) {
        match self.exit {
            exit::VALIDATION => ("validation", 400),
            exit::IO => ("io", 500),
            exit::USAGE => ("usage", 400),
            exit::CONFLICT => ("conflict", 409),
            exit::CHECK => ("check", 422),
            _ => ("internal", 500),
        }
    }
    /// `{"error": {kind, code, reason, message, hint?, details?}}`.
    pub fn envelope(&self) -> Value {
        let (kind, code) = self.kind();
        let mut e =
            json!({"kind": kind, "code": code, "reason": self.reason, "message": self.message});
        if let Some(h) = &self.hint {
            e["hint"] = json!(h);
        }
        if let Some(d) = &self.details {
            e["details"] = (**d).clone();
        }
        json!({"error": e})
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
            StoreError::Rule(reason, _) => Fail::new(exit::VALIDATION, reason, m),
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
impl From<KnowledgeError> for Fail {
    fn from(e: KnowledgeError) -> Self {
        use asd_knowledge::Kind as K;
        match e.kind {
            K::Missing => Fail::new(exit::VALIDATION, "noKnowledge", e.message)
                .hint("create or adopt a bundle with asd knowledge init"),
            K::Busy => Fail::new(exit::IO, "busy", e.message)
                .hint("another process is writing to the bundle; try the same command again"),
            K::Io => Fail::new(exit::IO, "knowledgeError", e.message),
            K::Rule => Fail::new(exit::VALIDATION, "knowledgeError", e.message),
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
            CheckError::Stopped => Fail::new(exit::CHECK, "checkStopped", m),
            CheckError::Start(..) => Fail::new(exit::IO, "checkDidNotStart", m),
        }
    }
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
