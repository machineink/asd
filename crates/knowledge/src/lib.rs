//! The only crate that uses akb.

/// The asd ontology, in Turtle. The bundle's copy is the source.
pub const ONTOLOGY: &str = include_str!("../../../knowledge/ontology/asd.ttl");
/// Namespace of every `asd:` term.
pub const NS: &str = "https://github.com/machineink/asd/ontology#";
