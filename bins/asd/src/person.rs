//! Confirmation from a person at a terminal. There is no flag or variable that skips it.

use crate::out::{Fail, exit};
use crate::project::at_terminal;
use std::io::{BufRead, Write};

/// Fail unless a person could answer. Call before showing anything.
pub fn require(actor: &str, what: &str) -> Result<(), Fail> {
    if !at_terminal() || !actor.starts_with("human:") {
        return Err(Fail::new(
            exit::VALIDATION,
            "personNeedsTerminal",
            format!("{what} needs a person at a terminal"),
        )
        .hint("ask a person to run this command themselves"));
    }
    Ok(())
}

/// Ask the person to type `expect`. Anything else cancels.
pub fn confirm(question: &str, expect: &str) -> Result<(), Fail> {
    eprint!("{question}\nType {expect} to confirm: ");
    let _ = std::io::stderr().flush();
    let mut line = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut line)
        .map_err(|e| Fail::io(e.to_string()))?;
    if line.trim() == expect {
        Ok(())
    } else {
        Err(Fail::new(
            exit::VALIDATION,
            "notConfirmed",
            "not confirmed; nothing was changed",
        ))
    }
}
