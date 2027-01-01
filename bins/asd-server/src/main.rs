//! `asd-server`: a read-only web view of an asd project.

use asd_ops::{Fail, exit};
use asd_server::{PORT, Reader, app, built, listen, serve};
use clap::Parser;
use std::{io::Write, path::PathBuf};
use tokio::signal::unix::{SignalKind, signal};

/// Show an asd project in a browser: is delivery on target, and if not, where? It only reads.
#[derive(Debug, Parser)]
#[command(version, max_term_width = 100)]
struct Cli {
    /// Folder of the project.
    #[arg(long, value_name = "DIR", default_value = ".")]
    project: PathBuf,
    /// Port to listen on. 0 picks a free one.
    #[arg(long, default_value_t = PORT)]
    port: u16,
    /// Address to listen on. Only this machine's own, localhost, until there is a sign-in.
    #[arg(long)]
    host: Option<String>,
}

async fn run(cli: Cli) -> Result<(), Fail> {
    let reader = Reader::new(&cli.project)?;
    let listeners = listen(cli.host.as_deref(), cli.port).await?;
    let at = listeners.first().and_then(|l| l.local_addr().ok());
    let failed = |e: std::io::Error| Fail::io(e.to_string());
    let (mut int, mut term) = (
        signal(SignalKind::interrupt()).map_err(failed)?,
        signal(SignalKind::terminate()).map_err(failed)?,
    );
    if let Some(a) = at {
        // By number, because another program could have localhost's other address.
        println!("asd-server: open http://{a}  (Ctrl-C stops it)");
        let _ = std::io::stdout().flush();
    }
    if !built() {
        eprintln!("note: this build has no web view, only the API and /metrics");
    }
    let set = |k: &str| std::env::var_os(k).is_some_and(|v| !v.is_empty());
    if set("OTEL_EXPORTER_OTLP_ENDPOINT")
        || set("OTEL_EXPORTER_OTLP_METRICS_ENDPOINT")
        || set("OTEL_EXPORTER_OTLP_TRACES_ENDPOINT")
    {
        reader.push();
    }
    tokio::select! {
        r = serve(listeners, app(reader)) => r.map_err(failed),
        _ = int.recv() => Ok(()),
        _ = term.recv() => Ok(()),
    }
}

fn main() {
    let cli = Cli::try_parse().unwrap_or_else(|e| {
        let _ = e.print();
        std::process::exit(if e.use_stderr() {
            exit::USAGE
        } else {
            exit::OK
        });
    });
    let rt = tokio::runtime::Runtime::new().map_err(|e| Fail::io(e.to_string()));
    let code = match rt.and_then(|rt| {
        let r = rt.block_on(run(cli));
        rt.shutdown_background();
        r
    }) {
        Ok(()) => exit::OK,
        Err(f) => {
            eprintln!("asd-server: {}", f.message);
            if let Some(h) = &f.hint {
                eprintln!("{h}");
            }
            f.exit
        }
    };
    std::process::exit(code);
}
