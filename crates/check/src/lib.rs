//! Command checks: hashing for approval, and running without a shell.
#![warn(missing_docs)]
pub mod secrets;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io::Read,
    os::unix::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

/// Most output kept from one run.
pub const MAX_OUTPUT: usize = 64 * 1024;

/// A command check. Its hash is what a person approves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandSpec {
    /// Program and arguments. Never passed to a shell.
    pub argv: Vec<String>,
    /// Exit code that counts as a pass.
    #[serde(default)]
    pub expect: i32,
    /// Time limit in seconds.
    #[serde(default = "ten_minutes")]
    pub timeout_s: u64,
}
fn ten_minutes() -> u64 {
    600
}
/// Hash of the canonical JSON.
fn sha(v: &impl Serialize) -> String {
    let json = serde_json::to_vec(v).expect("plain data serialises");
    format!("sha256:{}", hex(&Sha256::digest(json)))
}
fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

impl CommandSpec {
    /// SHA-256 over the canonical JSON. Any change gives a new hash, so approval is lost.
    pub fn hash(&self) -> String {
        sha(self)
    }
}

/// A question only a person can answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualSpec {
    /// What the person confirms.
    pub manual: String,
}

/// A knowledge bundle that must be sound.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeSpec {
    /// Its folder, from the top of the worktree.
    pub knowledge: String,
}

/// Any check, as written in a plan and as stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CheckSpec {
    /// A command.
    Command(CommandSpec),
    /// A person's judgement.
    Manual(ManualSpec),
    /// The state of a knowledge bundle.
    Knowledge(KnowledgeSpec),
}
impl CheckSpec {
    /// `command`, `manual` or `knowledge`.
    pub fn kind(&self) -> &'static str {
        match self {
            CheckSpec::Command(_) => "command",
            CheckSpec::Manual(_) => "manual",
            CheckSpec::Knowledge(_) => "knowledge",
        }
    }
    /// Hash of the definition.
    pub fn hash(&self) -> String {
        match self {
            CheckSpec::Command(c) => c.hash(),
            CheckSpec::Manual(m) => sha(m),
            CheckSpec::Knowledge(k) => sha(k),
        }
    }
    /// One line for a person to read before approving.
    pub fn describe(&self) -> String {
        match self {
            CheckSpec::Command(c) => format!(
                "{} (exit {}, {} s)",
                serde_json::to_string(&c.argv).expect("plain data serialises"),
                c.expect,
                c.timeout_s
            ),
            CheckSpec::Manual(m) => format!("a person confirms: {}", m.manual),
            CheckSpec::Knowledge(k) => format!(
                "the knowledge in {} has no errors or broken links",
                k.knowledge
            ),
        }
    }
}

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Outcome {
    Passed,
    Failed,
    TimedOut,
}
impl Outcome {
    /// Stored name.
    pub fn as_str(self) -> &'static str {
        match self {
            Outcome::Passed => "passed",
            Outcome::Failed => "failed",
            Outcome::TimedOut => "timed_out",
        }
    }
}

/// Hash of a run's output, as kept with its result.
pub fn output_hash(output: &str) -> String {
    format!("sha256:{}", hex(&Sha256::digest(output)))
}

/// Result of a run.
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct Run {
    pub outcome: Outcome,
    pub exit_code: Option<i32>,
    pub duration: Duration,
    pub output: String,
    pub output_hash: String,
}

/// Why a check did not run.
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum CheckError {
    #[error("check {0} is not approved on this machine; a person runs `asd approve`")]
    NotApproved(String),
    #[error("a check needs a program to run")]
    Empty,
    #[error("could not start {0}: {1}")]
    Start(String, std::io::Error),
}

/// Process group of the check running now, or 0.
static RUNNING: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

extern "C" fn stop_check(signal: libc::c_int) {
    let group = RUNNING.load(std::sync::atomic::Ordering::SeqCst);
    // SAFETY: kill and _exit are async-signal-safe and take plain integers.
    unsafe {
        if group > 0 {
            libc::kill(-group, libc::SIGKILL);
        }
        libc::_exit(128 + signal);
    }
}

/// Make Ctrl-C, SIGTERM and SIGHUP also stop a running check. It has its own process group, so
/// it would otherwise carry on alone. For programs that run one check at a time.
pub fn stop_checks_on_signal() {
    for s in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        // SAFETY: the handler only uses async-signal-safe calls.
        unsafe {
            libc::signal(
                s,
                stop_check as extern "C" fn(libc::c_int) as libc::sighandler_t,
            )
        };
    }
}

/// Run `spec` in `dir`. `approved` says whether this exact hash was approved here.
pub fn run(
    spec: &CommandSpec,
    dir: &Path,
    approved: impl Fn(&str) -> bool,
) -> Result<Run, CheckError> {
    let hash = spec.hash();
    if !approved(&hash) {
        return Err(CheckError::NotApproved(hash));
    }
    let (prog, args) = spec.argv.split_first().ok_or(CheckError::Empty)?;
    let start = Instant::now();
    let (mut rd, wr) = std::io::pipe().map_err(|e| CheckError::Start(prog.clone(), e))?;
    let wr2 = wr
        .try_clone()
        .map_err(|e| CheckError::Start(prog.clone(), e))?;
    // Its own process group, so a timeout also stops anything it started.
    let mut cmd = Command::new(prog);
    cmd.args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(wr)
        .stderr(wr2)
        .process_group(0)
        // A check must not act as the agent that started it.
        .env_remove("ASD_TOKEN")
        .env_remove("ASD_ACTOR");
    let mut child = cmd
        .spawn()
        .map_err(|e| CheckError::Start(prog.clone(), e))?;
    RUNNING.store(child.id() as i32, std::sync::atomic::Ordering::SeqCst);
    drop(cmd); // closes our copies of the pipe
    let shared = Arc::new(Mutex::new((Vec::new(), Sha256::new())));
    let sink = shared.clone();
    // Keeps the last 64 KB, where failures are reported, and hashes everything.
    let reader = std::thread::spawn(move || {
        let mut buf = [0u8; 8192];
        while let Ok(n) = rd.read(&mut buf) {
            if n == 0 {
                break;
            }
            let mut s = sink.lock().unwrap();
            s.1.update(&buf[..n]);
            s.0.extend_from_slice(&buf[..n]);
            if s.0.len() > 2 * MAX_OUTPUT {
                let cut = s.0.len() - MAX_OUTPUT;
                s.0.drain(..cut);
            }
        }
    });
    let limit = Duration::from_secs(spec.timeout_s);
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(20)),
            _ => break None,
        }
    };
    // Also after a normal exit: a background child would otherwise hold the pipe open.
    // SAFETY: kill takes plain integers; the negative PID addresses only the group made above.
    unsafe {
        libc::kill(-(child.id() as i32), libc::SIGKILL);
    }
    RUNNING.store(0, std::sync::atomic::Ordering::SeqCst);
    let _ = child.wait();
    let _ = reader.join();
    let (bytes, digest) = {
        let s = shared.lock().unwrap();
        (s.0.clone(), s.1.clone().finalize())
    };
    let tail = &bytes[bytes.len().saturating_sub(MAX_OUTPUT)..];
    let exit_code = status.and_then(|s| s.code());
    let outcome = match status {
        None => Outcome::TimedOut,
        Some(_) if exit_code == Some(spec.expect) => Outcome::Passed,
        Some(_) => Outcome::Failed,
    };
    Ok(Run {
        outcome,
        exit_code,
        duration: start.elapsed(),
        output: String::from_utf8_lossy(tail).into_owned(),
        output_hash: format!("sha256:{}", hex(&digest)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sh(s: &str, timeout_s: u64) -> CommandSpec {
        CommandSpec {
            argv: vec!["sh".into(), "-c".into(), s.into()],
            expect: 0,
            timeout_s,
        }
    }
    #[test]
    fn unapproved_checks_never_start() {
        let d = tempfile::tempdir().unwrap();
        assert!(matches!(
            run(&sh("touch ran", 5), d.path(), |_| false),
            Err(CheckError::NotApproved(_))
        ));
        assert!(!d.path().join("ran").exists());
    }
    #[test]
    fn any_edit_changes_the_hash() {
        let a = sh("true", 5);
        assert_ne!(a.hash(), sh("true ", 5).hash());
        assert_ne!(
            a.hash(),
            CommandSpec {
                expect: 1,
                ..a.clone()
            }
            .hash()
        );
        assert_ne!(a.hash(), sh("true", 6).hash());
    }
    #[test]
    fn records_failure_and_both_streams() {
        let r = run(
            &sh("echo out; echo err >&2; exit 3", 5),
            Path::new("."),
            |_| true,
        )
        .unwrap();
        assert_eq!((r.outcome, r.exit_code), (Outcome::Failed, Some(3)));
        assert!(r.output.contains("out") && r.output.contains("err"));
    }
    #[test]
    fn arguments_are_not_expanded() {
        let r = run(
            &CommandSpec {
                argv: vec!["echo".into(), "$HOME; rm x".into()],
                expect: 0,
                timeout_s: 5,
            },
            Path::new("."),
            |_| true,
        )
        .unwrap();
        assert_eq!(r.output, "$HOME; rm x\n");
    }
    #[test]
    fn a_timeout_stops_grandchildren() {
        let d = tempfile::tempdir().unwrap();
        let r = run(&sh("(sleep 3; touch late) & sleep 30", 1), d.path(), |_| {
            true
        })
        .unwrap();
        assert_eq!(r.outcome, Outcome::TimedOut);
        assert!(r.duration < Duration::from_millis(2500), "{:?}", r.duration);
        std::thread::sleep(Duration::from_secs(3));
        assert!(!d.path().join("late").exists());
    }
    #[test]
    fn long_output_keeps_the_end() {
        let r = run(
            &sh("head -c 300000 /dev/zero | tr '\\0' a; echo END", 10),
            Path::new("."),
            |_| true,
        )
        .unwrap();
        assert!(r.output.len() <= MAX_OUTPUT && r.output.ends_with("END\n"));
    }
}
