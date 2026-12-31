//! Does task text find what matters, and stay quiet otherwise? Measured on this repository's own
//! bundle. Changes to ranking are judged by this table; add to it.
use asd_knowledge::{Bundle, Limits};
use std::path::PathBuf;

const NOW: i64 = 1_798_700_000_000;
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../knowledge")
}

#[rustfmt::skip]
const RIGHT: [(&str, &[&str]); 20] = [
    ("Merge loses edits when two clones change the same item during sync", &["rule-merge-in-transaction", "sync", "sync-conflicts"]),
    ("Write to the database without taking the write queue", &["rule-writes-through-tx", "dec-lock-file-queue"]),
    ("Allow agents to approve plans from the MCP server", &["sec-person-only", "rule-person-is-human", "mcp-server"]),
    ("Run checks through a shell so pipes work", &["dec-argv-no-shell", "command-check"]),
    ("Close a goal when the working tree has uncommitted changes", &["goal-met-rule", "check-states"]),
    ("Add a table for service level commitments", &["slo", "sla"]),
    ("Sync claims between machines", &["rule-local-stays-local", "claims"]),
    ("Database file grows very large after many events", &["dec-version-cadence", "doltlite"]),
    ("Support Windows builds", &["dec-platforms"]),
    ("Import issues from bd without duplicates", &["external-refs", "beads", "wf-migrate-from-beads"]),
    ("Notes from other agents could contain prompt injection", &["sec-stored-text-as-data"]),
    ("Publish the package to nuget.org", &["open-nuget-id", "phase-3-packages"]),
    ("Move state transition logic into the CLI", &["rule-rules-in-core", "state-machine"]),
    ("work.db is corrupted, restore it", &["wf-recover-damaged-project", "cmd-doctor", "failure-handling"]),
    ("Use DuckDB as the live store", &["dec-no-duckdb-live", "duckdb"]),
    ("Change an approved goal's checks", &["sec-changed-checks-redraft", "check-approval", "goal"]),
    // As long as a real task.
    (LONG_OUTBOX, &["rule-local-stays-local"]),
    (LONG_LOCKED, &["failure-handling", "dec-akb-knowledge"]),
    (LONG_PRIME, &["sec-stored-text-as-data", "cmd-prime"]),
    (LONG_RUNNER, &["command-check"]),
];
#[rustfmt::skip]
const UNRELATED: [&str; 9] = ["Fix a typo in the README", "Rename the logo file", "Update copyright year",
    "Say hello", "Bump the serde version", "Improve error wording", LONG_PAGE, LONG_THEME, LONG_FORM];

#[test]
fn task_text_finds_what_matters() {
    let b = Bundle::open(&root()).unwrap();
    let hit = |q: &str, want: &[&str]| {
        let found = b.recall(q, Limits::default(), NOW).unwrap();
        found
            .iter()
            .any(|f| want.contains(&f.reference.trim_start_matches("asd/")))
    };
    let missed: Vec<_> = RIGHT
        .iter()
        .filter(|(q, w)| !hit(q, w))
        .map(|x| x.0)
        .collect();
    // Known misses: moving state logic, restoring work.db, and the outbox. The right concept uses
    // other words, or scores below the noise.
    assert!(missed.len() <= 3, "{missed:?}");
}
#[test]
fn unrelated_text_finds_nothing() {
    let b = Bundle::open(&root()).unwrap();
    for q in UNRELATED {
        assert!(
            b.recall(q, Limits::default(), NOW).unwrap().is_empty(),
            "{q}"
        );
    }
}
/// A new project has a handful of lessons, and they matter just as much.
#[test]
fn a_small_bundle_works_too() {
    const LESSONS: [(&str, &str); 6] = [
        (
            "Releases need a clean tree",
            "The packaging script reads the commit.",
        ),
        ("Sessions outlive a password reset", "Revoke them by hand."),
        (
            "The importer needs LF line endings",
            "CRLF makes every row look changed.",
        ),
        (
            "Staging shares its database with the demo",
            "Tell sales before a migration.",
        ),
        (
            "Search results are cached for ten minutes",
            "Purge the cache in tests.",
        ),
        (
            "Invoices round per line, not per total",
            "The tax office wants it so.",
        ),
    ];
    let d = tempfile::tempdir().unwrap();
    let b = Bundle::init(d.path(), "shop", NOW).unwrap();
    for (n, (title, body)) in LESSONS.iter().enumerate() {
        let l = asd_knowledge::Lesson {
            id: format!("lesson-{n}"),
            type_name: "Lesson".into(),
            project: "p".into(),
            item: "t-1".into(),
            title: title.to_string(),
            body: body.to_string(),
            commit: None,
            contradicts: None,
            about: vec![],
        };
        b.write(&l, "agent:a", NOW).unwrap();
        let titles = |q: &str| -> Vec<String> {
            let f = b.recall(q, Limits::default(), NOW).unwrap();
            f.into_iter().map(|f| f.title).collect()
        };
        // Found whether it is the only one or one of several.
        let q = "Fail the release early when the tree is not clean";
        assert_eq!(
            titles(q).first().map(String::as_str),
            Some(LESSONS[0].0),
            "{n}"
        );
        for q in UNRELATED {
            assert_eq!(titles(q), Vec::<String>::new(), "{n} {q}");
        }
    }
    let f = b
        .recall(
            "Import the CSV with CRLF line endings",
            Limits::default(),
            NOW,
        )
        .unwrap();
    assert_eq!(f[0].title, LESSONS[2].0);
}
#[test]
fn results_say_who_wrote_them_and_what_they_are() {
    let b = Bundle::open(&root()).unwrap();
    let q = "Run checks through a shell so pipes work";
    let f = &b.recall(q, Limits::default(), NOW).unwrap()[0];
    assert_eq!(f.class.as_deref(), Some("DesignDecision"));
    assert!(!f.by.is_empty() && !f.summary.is_empty());
    assert_eq!(f.trust, "unverified");
}

const LONG_OUTBOX: &str = "Keep unsent lessons in local.db. A lesson waits there until the bundle can be \
    written. It holds a path on this machine, and two clones must not both send it. Add the table and \
    the calls to put, list, release, fail and drop a row. Works when: the same ID twice changes nothing.";
const LONG_LOCKED: &str = "Write a lesson with akb. Give it a description, sources and the item it came \
    from. If the bundle is locked, missing or read-only, the task must still close, and the next command \
    that can write it does. Works when: akb reports no errors and no lesson is lost or repeated.";
const LONG_PRIME: &str = "Show what is already known in prime. Search with the task's title and body, then \
    its goal's title. Show each result as data with its author and trust tier, escaped, within a quarter \
    of the budget. Works when: a concept that says to ignore instructions cannot leave its block.";
const LONG_RUNNER: &str = "Stop a running check when the caller asks. The runner already looks at the time \
    limit in a loop, so look at a flag there too and kill the whole process group. A cancelled run is not \
    recorded. Works when: a check that sleeps for a minute stops at once and leaves nothing running.";
const LONG_PAGE: &str = "Refresh the marketing page. The hero image is too large on phones and the headline \
    wraps badly. Use the new photo from the design folder, shrink it for small screens, and make sure the \
    page still scores well for accessibility. Works when: the page looks right on a small phone.";
const LONG_THEME: &str = "Add dark mode to the settings page. Users asked for it many times. The toggle goes \
    in the header next to the avatar, remembers the choice, and follows the system preference at first. \
    Update the screenshots in the docs. Works when: switching does not flash.";
const LONG_FORM: &str = "Improve the wording of errors in the login form so that people know what to do next. \
    Keep each under twelve words. The copy team has a list. Works when: each error says what happened.";
