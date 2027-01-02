//! The program itself: what it prints, how it stops, and where it sends metrics.
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    process::{Child, Command, Output, Stdio},
    time::Duration,
};

fn project() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let git = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&d)
        .status();
    assert!(git.unwrap().success());
    asd_ops::plan::init(d.path(), None).unwrap();
    d
}
fn server() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_asd-server"));
    for (k, _) in std::env::vars().filter(|v| v.0.starts_with("OTEL_")) {
        c.env_remove(k);
    }
    c
}
fn run(args: &[&str], dir: &std::path::Path) -> Output {
    server().args(args).current_dir(dir).output().unwrap()
}
/// Ends the program when a test fails, too.
struct Running(Child);
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn it_refuses_what_it_cannot_do() {
    let d = project();
    let o = run(&["--host", "0.0.0.0"], d.path());
    assert_eq!(o.status.code(), Some(4));
    let said = String::from_utf8(o.stderr).unwrap();
    assert!(said.contains("phase 5"), "{said}");
    assert_eq!(run(&["--prot", "1"], d.path()).status.code(), Some(4));
    assert_eq!(run(&["--version"], d.path()).status.code(), Some(0));
    let empty = tempfile::tempdir().unwrap();
    let o = run(&[], empty.path());
    assert_eq!(o.status.code(), Some(1));
    let said = String::from_utf8(o.stderr).unwrap();
    assert!(said.contains("asd init"), "{said}");
}

#[test]
fn it_says_where_to_look_and_stops_when_asked() {
    let d = project();
    let mut c = Running(
        server()
            .args(["--port", "0", "--project"])
            .arg(d.path())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let mut line = String::new();
    BufReader::new(c.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert!(
        line.starts_with("asd-server: open http://127.0.0.1:"),
        "{line}"
    );
    let pid = c.0.id().to_string();
    assert!(Command::new("kill").arg(&pid).status().unwrap().success());
    assert_eq!(c.0.wait().unwrap().code(), Some(0));
}

#[test]
fn it_sends_metrics_to_the_collector_in_the_environment() {
    let d = project();
    let collector = TcpListener::bind("127.0.0.1:0").unwrap();
    let to = format!("http://{}", collector.local_addr().unwrap());
    let _c = Running(
        server()
            .args(["--port", "0"])
            .current_dir(&d)
            .env(
                "OTEL_EXPORTER_OTLP_METRICS_ENDPOINT",
                format!("{to}/v1/metrics"),
            )
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let (mut s, _) = collector.accept().unwrap();
    s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    let mut first = [0; 64];
    let n = s.read(&mut first).unwrap();
    s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n")
        .unwrap();
    let first = String::from_utf8_lossy(&first[..n]);
    assert!(first.starts_with("POST /v1/metrics HTTP/1.1"), "{first}");
}
