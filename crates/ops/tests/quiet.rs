//! The MCP server speaks JSON-RPC on stdout, so one stray line would break it.
#[test]
fn nothing_prints_or_asks() {
    for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
        let p = f.unwrap().path();
        let text = std::fs::read_to_string(&p).unwrap();
        for bad in ["println!", "print!(", "stdout()", "at_terminal", "person::"] {
            let line = text
                .lines()
                .find(|l| l.contains(bad) && !l.contains("eprint") && !l.trim().starts_with("//"));
            assert!(line.is_none(), "{}: {line:?}", p.display());
        }
    }
}
