//! One small SQL interface over two engines. Both export the `sqlite3_*` C symbols, so a
//! binary can contain only one of them.
use crate::StoreError;
use std::path::Path;

#[cfg(all(feature = "doltlite", feature = "sqlite"))]
compile_error!("choose one engine: use --no-default-features --features sqlite");
#[cfg(not(any(feature = "doltlite", feature = "sqlite")))]
compile_error!("choose an engine: doltlite or sqlite");

/// A bound or returned value.
#[derive(Debug, Clone, PartialEq)]
#[allow(missing_docs)]
pub enum Val {
    Null,
    Int(i64),
    Text(String),
}
impl From<&str> for Val {
    fn from(s: &str) -> Self {
        Val::Text(s.into())
    }
}
impl From<String> for Val {
    fn from(s: String) -> Self {
        Val::Text(s)
    }
}
impl From<i64> for Val {
    fn from(i: i64) -> Self {
        Val::Int(i)
    }
}
impl<T: Into<Val>> From<Option<T>> for Val {
    fn from(o: Option<T>) -> Self {
        o.map_or(Val::Null, Into::into)
    }
}
impl Val {
    /// Integer, or an error naming the problem.
    pub fn int(&self) -> Result<i64, StoreError> {
        if let Val::Int(i) = self {
            Ok(*i)
        } else {
            Err(StoreError::Corrupt(format!(
                "expected an integer, got {self:?}"
            )))
        }
    }
    /// Text, or an error naming the problem.
    pub fn text(&self) -> Result<String, StoreError> {
        if let Val::Text(s) = self {
            Ok(s.clone())
        } else {
            Err(StoreError::Corrupt(format!("expected text, got {self:?}")))
        }
    }
    /// Text or null.
    pub fn opt_text(&self) -> Option<String> {
        if let Val::Text(s) = self {
            Some(s.clone())
        } else {
            None
        }
    }
    /// Integer or null.
    pub fn opt_int(&self) -> Option<i64> {
        if let Val::Int(i) = self {
            Some(*i)
        } else {
            None
        }
    }
}

/// The write queue. Engine locks retry with sleeps, so a busy writer can starve others;
/// the operating system queues waiters on this file instead.
fn lock_file(db: &Path) -> Result<std::fs::File, StoreError> {
    std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(db.with_extension("lock"))
        .map_err(|e| StoreError::Sql(format!("lock file: {e}")))
}

/// Hold a database's write queue until the result is dropped. For tools that copy or replace
/// the file itself.
pub fn hold_writes(db: &Path) -> Result<std::fs::File, StoreError> {
    let f = lock_file(db)?;
    f.lock()
        .map_err(|e| StoreError::Sql(format!("lock: {e}")))?;
    Ok(f)
}

/// How long a command waits for another writer.
const BUSY_MS: u32 = 10_000;

#[cfg(feature = "doltlite")]
mod engine {
    use super::*;
    use doltlite::{Connection, Value};
    /// A connection.
    pub struct Db(Connection, pub(super) std::fs::File);
    fn err(e: doltlite::Error) -> StoreError {
        StoreError::Sql(e.to_string())
    }
    fn bind(p: &[Val]) -> Vec<Value> {
        p.iter()
            .map(|v| match v {
                Val::Null => Value::Null,
                Val::Int(i) => Value::from(*i),
                Val::Text(s) => Value::from(s.as_str()),
            })
            .collect()
    }
    impl Db {
        /// Open or create a database file.
        pub fn open(p: &Path) -> Result<Db, StoreError> {
            let c = Connection::open(p).map_err(err)?;
            c.busy_timeout(BUSY_MS as i32).map_err(err)?;
            Ok(Db(c, lock_file(p)?))
        }
        /// Run statements without results.
        pub fn batch(&self, sql: &str) -> Result<(), StoreError> {
            self.0.execute_batch(sql).map_err(err)
        }
        /// Run one statement and return every row.
        pub fn query(&self, sql: &str, p: &[Val]) -> Result<Vec<Vec<Val>>, StoreError> {
            self.0
                .query(sql, &bind(p))
                .map_err(err)?
                .iter()
                .map(|r| {
                    r.values()
                        .iter()
                        .map(|v| {
                            if v.is_null() {
                                Ok(Val::Null)
                            } else if let Some(i) = v.as_i64() {
                                Ok(Val::Int(i))
                            } else if let Some(s) = v.as_str() {
                                Ok(Val::Text(s.into()))
                            } else {
                                Err(StoreError::Corrupt("unsupported column type".into()))
                            }
                        })
                        .collect()
                })
                .collect()
        }
        /// This engine keeps versions and can sync.
        pub const CAN_SYNC: bool = true;
        /// Reclaim space from superseded chunks.
        pub fn reclaim(&self) -> Result<(), StoreError> {
            self.query("SELECT dolt_gc()", &[]).map(drop)
        }
        /// Record a version. Another process may already have included this change.
        pub fn commit_version(&self, msg: &str) -> Result<(), StoreError> {
            match self.query("SELECT dolt_commit('-A', '-m', ?)", &[msg.into()]) {
                Err(StoreError::Sql(m)) if m.contains("nothing to commit") => Ok(()),
                r => r.map(drop),
            }
        }
    }
}

/// Refuse a healthy file that only the other engine can read. Otherwise it looks damaged.
/// DoltLite reads SQLite's files, so only a SQLite build has this problem.
pub fn check_engine(p: &Path) -> Result<(), StoreError> {
    use std::io::Read;
    let mut head = [0u8; 4];
    let read = std::fs::File::open(p).and_then(|mut f| f.read_exact(&mut head));
    if cfg!(feature = "sqlite") && read.is_ok() && &head == b"CTLD" {
        let name = p.file_name().unwrap_or(p.as_os_str());
        return Err(StoreError::OtherEngine(name.to_string_lossy().into()));
    }
    Ok(())
}

#[cfg(all(feature = "sqlite", not(feature = "doltlite")))]
mod engine {
    use super::*;
    use rusqlite::{Connection, types::Value};
    /// A connection.
    pub struct Db(Connection, pub(super) std::fs::File);
    fn err(e: rusqlite::Error) -> StoreError {
        StoreError::Sql(e.to_string())
    }
    impl Db {
        /// Open or create a database file.
        pub fn open(p: &Path) -> Result<Db, StoreError> {
            check_engine(p)?;
            let c = Connection::open(p).map_err(err)?;
            c.busy_timeout(std::time::Duration::from_millis(BUSY_MS.into()))
                .map_err(err)?;
            Ok(Db(c, lock_file(p)?))
        }
        /// Run statements without results.
        pub fn batch(&self, sql: &str) -> Result<(), StoreError> {
            self.0.execute_batch(sql).map_err(err)
        }
        /// Run one statement and return every row.
        pub fn query(&self, sql: &str, p: &[Val]) -> Result<Vec<Vec<Val>>, StoreError> {
            let p: Vec<Value> = p
                .iter()
                .map(|v| match v {
                    Val::Null => Value::Null,
                    Val::Int(i) => Value::Integer(*i),
                    Val::Text(s) => Value::Text(s.clone()),
                })
                .collect();
            let mut st = self.0.prepare(sql).map_err(err)?;
            let n = st.column_count();
            let mut rows = st.query(rusqlite::params_from_iter(p)).map_err(err)?;
            let mut out = vec![];
            while let Some(r) = rows.next().map_err(err)? {
                out.push(
                    (0..n)
                        .map(|i| match r.get::<_, Value>(i).map_err(err)? {
                            Value::Null => Ok(Val::Null),
                            Value::Integer(i) => Ok(Val::Int(i)),
                            Value::Text(s) => Ok(Val::Text(s)),
                            _ => Err(StoreError::Corrupt("unsupported column type".into())),
                        })
                        .collect::<Result<Vec<_>, _>>()?,
                );
            }
            Ok(out)
        }
        /// SQLite keeps no versions to sync.
        pub const CAN_SYNC: bool = false;
        /// SQLite reuses free pages, so there is nothing to do.
        pub fn reclaim(&self) -> Result<(), StoreError> {
            Ok(())
        }
        /// SQLite keeps no versions.
        pub fn commit_version(&self, _msg: &str) -> Result<(), StoreError> {
            Ok(())
        }
    }
}
pub use engine::Db;

impl Db {
    /// Run `f` while holding the write queue.
    pub fn exclusive<T>(&self, f: impl FnOnce() -> Result<T, StoreError>) -> Result<T, StoreError> {
        self.1
            .lock()
            .map_err(|e| StoreError::Sql(format!("lock: {e}")))?;
        let r = f();
        let _ = self.1.unlock();
        r
    }
    /// Run `f` in one immediate transaction. Any error rolls it back.
    pub fn tx<T>(&self, f: impl FnOnce(&Db) -> Result<T, StoreError>) -> Result<T, StoreError> {
        self.exclusive(|| {
            self.batch("BEGIN IMMEDIATE")?;
            match f(self).and_then(|v| self.batch("COMMIT").map(|()| v)) {
                Ok(v) => Ok(v),
                Err(e) => {
                    let _ = self.batch("ROLLBACK");
                    Err(e)
                }
            }
        })
    }
}
