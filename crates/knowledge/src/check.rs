//! The knowledge check: is the bundle sound enough to rely on?

use crate::{Bundle, KnowledgeError, Result, instant};
use akb_aixf::AixfBundle;
use akb_okf::validate::{Options, Report};
use akb_ontology::MappingStatus;

/// Most problems listed.
const SHOWN: usize = 20;
/// akb only warns about these, because its format tolerates them. Here they mislead an agent.
const ALSO: [&str; 2] = ["okf/links/broken", "aixf/links/unresolved"];

impl Bundle {
    /// True if akb finds no errors, every link leads somewhere and every class exists. Otherwise the text says what is wrong.
    ///
    /// A class that does not exist also fails: it would quietly leave the concept out of what
    /// agents are shown.
    pub fn check(&self, now: i64) -> Result<(bool, String)> {
        let b = AixfBundle::load(&self.root).map_err(KnowledgeError::io)?;
        let at = Options::at(instant(now));
        let errors = |r: Report| {
            r.findings
                .into_iter()
                .filter(|f| {
                    f.severity == akb_okf::rules::Severity::Error || ALSO.contains(&f.rule.as_str())
                })
                .map(|f| format!("{}: {} ({})", f.path, f.message, f.rule))
        };
        let mut bad: Vec<String> = errors(akb_okf::validate::validate(&b.okf, at)).collect();
        bad.extend(errors(akb_aixf::validate::validate(&b, at)));
        let cover = self.ontology.check(&b.okf);
        let unknown = |s: MappingStatus| s == MappingStatus::UnknownClass;
        bad.extend(cover.types.iter().filter(|t| unknown(t.status)).map(|t| {
            let class = t.mapped_class.as_deref().unwrap_or_default();
            format!(
                "the type {:?} is mapped to {class}, which does not exist",
                t.type_name
            )
        }));
        bad.extend(
            cover
                .overrides
                .iter()
                .filter(|o| unknown(o.status))
                .map(|o| format!("{}: x-okf-class {} does not exist", o.path, o.class)),
        );
        bad.sort();
        bad.dedup();
        let n = bad.len();
        if n == 0 {
            return Ok((
                true,
                format!("{} concepts, no errors", b.okf.concepts.len()),
            ));
        }
        bad.truncate(SHOWN);
        if n > SHOWN {
            bad.push(format!("and {} more", n - SHOWN));
        }
        Ok((false, bad.join("\n")))
    }
}
