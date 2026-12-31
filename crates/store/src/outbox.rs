//! Knowledge waiting to be written. It lives in `local.db`, because it names a folder on this
//! machine and must not be sent by two clones.
use crate::{MAX_TEXT, Result, Store, StoreError, Val, event, get, guard};
use serde_json::{Value, json};

/// Something to write to a bundle.
#[derive(Debug, Clone, PartialEq)]
#[allow(missing_docs)]
pub struct Pending {
    /// The same words about the same item have the same ID.
    pub id: String,
    pub item: String,
    /// The bundle's folder.
    pub root: String,
    pub payload: Value,
    pub actor: String,
    /// Waiting for its item to close. Sent only once that has happened.
    pub held: bool,
    /// Why the last attempt failed.
    pub error: Option<String>,
}

fn row(r: &[Val]) -> Result<Pending> {
    Ok(Pending {
        id: r[0].text()?,
        item: r[1].text()?,
        root: r[2].text()?,
        payload: serde_json::from_str(&r[3].text()?)
            .map_err(|e| StoreError::Corrupt(format!("outbox: {e}")))?,
        actor: r[4].text()?,
        held: r[5].int()? != 0,
        error: r[6].opt_text(),
    })
}

impl Store {
    fn outbox_run(&self, sql: &str, p: &[Val]) -> Result<()> {
        self.local.tx(|db| db.query(sql, p)).map(drop)
    }
    /// Keep it until it is written. Putting the same ID again changes nothing.
    pub fn outbox_put(&self, p: &Pending, now: i64) -> Result<()> {
        guard("lesson", &p.payload.to_string(), MAX_TEXT)?;
        self.outbox_run(
            "INSERT OR IGNORE INTO outbox(id, item_id, root, payload, actor, held, at) VALUES(?,?,?,?,?,?,?)",
            &[
                p.id.as_str().into(),
                p.item.as_str().into(),
                p.root.as_str().into(),
                p.payload.to_string().into(),
                p.actor.as_str().into(),
                i64::from(p.held).into(),
                now.into(),
            ],
        )
    }
    /// Everything waiting, oldest first.
    pub fn outbox(&self) -> Result<Vec<Pending>> {
        self.local
            .query(
                "SELECT id, item_id, root, payload, actor, held, error FROM outbox ORDER BY at, id",
                &[],
            )?
            .iter()
            .map(|r| row(r))
            .collect()
    }
    /// Its item closed, so it may be sent.
    pub fn outbox_release(&self, id: &str) -> Result<()> {
        self.outbox_run("UPDATE outbox SET held = 0 WHERE id = ?", &[id.into()])
    }
    /// Remember why it could not be sent.
    pub fn outbox_fail(&self, id: &str, error: &str) -> Result<()> {
        self.outbox_run(
            "UPDATE outbox SET error = ? WHERE id = ?",
            &[error.into(), id.into()],
        )
    }
    /// Send it to another folder.
    pub fn outbox_move(&self, id: &str, root: &str) -> Result<()> {
        self.outbox_run(
            "UPDATE outbox SET root = ?, error = NULL WHERE id = ?",
            &[root.into(), id.into()],
        )
    }
    /// Forget it.
    pub fn outbox_drop(&self, id: &str) -> Result<()> {
        self.outbox_run("DELETE FROM outbox WHERE id = ?", &[id.into()])
    }
    /// It was written: record the link on the item, once, then forget it. The event goes first,
    /// so a crash between the two repeats the check and not the event.
    pub fn learned(&self, p: &Pending, reference: &str, now: i64) -> Result<()> {
        self.work.tx(|db| {
            get(db, &p.item)?;
            let seen = db.query(
                "SELECT data FROM event WHERE item_id = ? AND type = 'learned'",
                &[p.item.as_str().into()],
            )?;
            let data = json!({"ref": reference, "title": p.payload["title"]});
            let has = |r: &Vec<Val>| {
                let d = r[0].opt_text().unwrap_or_default();
                serde_json::from_str::<Value>(&d).is_ok_and(|v| v["ref"] == reference)
            };
            if seen.iter().any(has) {
                return Ok(());
            }
            event(db, &p.item, now, &p.actor, "learned", &data)
        })?;
        self.outbox_drop(&p.id)
    }
}
