//! asd over MCP: the tools, and the adapter that serves them on stdin and stdout.

mod server;
mod tools;

pub use server::serve_stdio;
pub use tools::{Page, Tool, Toolbox};
