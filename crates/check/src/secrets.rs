//! Secret patterns. Reports the kind of secret and never the value.
use regex::Regex;
use std::sync::LazyLock;

static PATTERNS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    [
        ("aws-access-key", r"\b(?:AKIA|ASIA)[A-Z0-9]{16}\b"),
        (
            "github-token",
            r"\b(?:gh[pousr]_[A-Za-z0-9]{36,}|github_pat_[A-Za-z0-9_]{60,})",
        ),
        ("private-key", r"-----BEGIN (?:[A-Z]+ )*PRIVATE KEY-----"),
        ("slack-token", r"\bxox[abprs]-[A-Za-z0-9-]{20,}"),
        (
            "jwt",
            r"\beyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}",
        ),
    ]
    .into_iter()
    .map(|(n, p)| (n, Regex::new(p).expect("static pattern")))
    .collect()
});

/// Name of the first secret format present.
pub fn find(s: &str) -> Option<&'static str> {
    PATTERNS
        .iter()
        .find(|(_, r)| r.is_match(s))
        .map(|(n, _)| *n)
}
/// Replace every secret with its format's name.
pub fn redact(s: &str) -> String {
    PATTERNS.iter().fold(s.to_string(), |s, (n, r)| {
        r.replace_all(&s, format!("[redacted:{n}]")).into_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn samples() -> Vec<(&'static str, String)> {
        vec![
            ("aws-access-key", ["AKIA", "ABCDEFGHIJKLMNOP"].concat()),
            ("github-token", ["ghp_", &"a1B2".repeat(9)].concat()),
            ("private-key", ["-----BEGIN ", "PRIVATE KEY-----"].concat()),
            (
                "slack-token",
                ["xoxb-", "123456789012-abcdefghijkl"].concat(),
            ),
            (
                "jwt",
                [
                    "eyJhbGciOiJIUzI1NiJ9",
                    ".eyJzdWIiOiIxMjM0NSJ9",
                    ".abcdefghijklmnop",
                ]
                .concat(),
            ),
        ]
    }
    #[test]
    fn finds_and_redacts_each_format() {
        for (name, s) in samples() {
            let text = format!("before {s} after");
            assert_eq!(find(&text), Some(name));
            assert_eq!(redact(&text), format!("before [redacted:{name}] after"));
        }
    }
    #[test]
    fn hashes_and_ids_are_not_secrets() {
        assert_eq!(
            find("commit 60eff536583e7bbd78d1da832fd3c9b237ad0c9b for t-9fx3a"),
            None
        );
    }
}
