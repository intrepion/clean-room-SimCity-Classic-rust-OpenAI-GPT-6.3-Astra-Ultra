use crate::{
    Role,
    ebbstreet::v1::{Snapshot, SubmitRequest},
};
use connectrpc::ConnectError;
use ebbstreet_engine::{City, Command, Crossing};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use std::{
    io,
    path::Path,
    sync::{Arc, Mutex},
};

pub(crate) struct Session(Arc<Mutex<Connection>>);

fn unavailable<T>(_: T) -> ConnectError {
    ConnectError::internal("Session unavailable")
}

impl Session {
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut db = Connection::open(path).map_err(io::Error::other)?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(io::Error::other)?;
        let version = tx
            .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .map_err(io::Error::other)?;
        let id = tx
            .query_row("PRAGMA application_id", [], |r| r.get::<_, i64>(0))
            .map_err(io::Error::other)?;
        match (version, id) {
            (0, 0) => {
                if tx
                    .query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema)", [], |r| {
                        r.get::<_, bool>(0)
                    })
                    .map_err(io::Error::other)?
                {
                    return Err(io::Error::other("Expected an empty database"));
                }
                tx.execute_batch(include_str!("../migrations/001.sql"))
                    .map_err(io::Error::other)?;
                tx.execute("INSERT INTO city VALUES(1,1,?1)", [City::new(42).save()])
                    .map_err(io::Error::other)?;
            }
            (1, 0x45424253) => (),
            _ => return Err(io::Error::other("Unsupported session schema")),
        }
        tx.commit().map_err(io::Error::other)?;
        Ok(Self(Arc::new(Mutex::new(db))))
    }

    pub async fn process(
        &self,
        action: Option<(Role, SubmitRequest)>,
    ) -> Result<Snapshot, ConnectError> {
        let db = self.0.clone();
        tokio::task::spawn_blocking(move || {
            let mut db = db.lock().map_err(unavailable)?;
            let behavior = if action.is_some() {
                TransactionBehavior::Immediate
            } else {
                TransactionBehavior::Deferred
            };
            let tx = db
                .transaction_with_behavior(behavior)
                .map_err(unavailable)?;
            let (mut revision, save): (u32, String) = tx
                .query_row("SELECT revision,snapshot FROM city WHERE id=1", [], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })
                .map_err(unavailable)?;
            let mut city = City::load(&save).map_err(unavailable)?;
            let applied_revision = match action {
                None => 0,
                Some((role, order)) => submit(&tx, role, &order, &mut city, &mut revision)?,
            };
            tx.commit().map_err(unavailable)?;
            Ok(Snapshot {
                revision: revision.into(),
                applied_revision: applied_revision.into(),
                state_hash: format!("{:016x}", city.hash()),
                tick: city.tick(),
                coins: city.money(),
                save_json: city.save(),
                loaves: city.loaves(),
                shifts: city.shifts(),
                status: format!("{:?}", city.status()),
                ..Default::default()
            })
        })
        .await
        .map_err(unavailable)?
    }
}

// Check receipts before comparing revisions. A retry may arrive after other commits.
fn submit(
    tx: &Transaction<'_>,
    role: Role,
    order: &SubmitRequest,
    city: &mut City,
    revision: &mut u32,
) -> Result<u32, ConnectError> {
    let role = match role {
        Role::Host => "host",
        Role::Planner => "planner",
    };
    let receipt: Option<(u32, String, u32)> = tx
        .query_row(
            "SELECT applied_revision,project,ticks FROM receipts WHERE role=?1 AND request_id=?2",
            params![role, order.request_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(unavailable)?;
    if let Some((applied, project, ticks)) = receipt {
        if order.expected_revision.checked_add(1) == Some(u64::from(applied))
            && order.project == project
            && order.ticks == ticks
        {
            return Ok(applied);
        }
        return Err(ConnectError::already_exists("Request ID already used"));
    }
    if u64::from(*revision) != order.expected_revision {
        return Err(ConnectError::aborted(
            "Revision changed. Read the city before submitting again.",
        ));
    }
    apply(city, order)?;
    let next = revision
        .checked_add(1)
        .ok_or_else(|| ConnectError::failed_precondition("Revision limit exceeded"))?;
    tx.execute(
        "UPDATE city SET revision=?1,snapshot=?2 WHERE id=1",
        params![next, city.save()],
    )
    .map_err(unavailable)?;
    tx.execute("INSERT INTO receipts(role,request_id,project,ticks,applied_revision) VALUES(?1,?2,?3,?4,?5)",
        params![role,order.request_id,order.project,order.ticks,next]).map_err(unavailable)?;
    *revision = next;
    Ok(next)
}

fn apply(city: &mut City, order: &SubmitRequest) -> Result<(), ConnectError> {
    if order.ticks > 0 {
        let ticks = u64::from(order.ticks);
        if city.tick() + ticks > ebbstreet_engine::MAX_TICKS {
            return Err(ConnectError::failed_precondition("Tick limit exceeded"));
        }
        city.advance(ticks);
        return Ok(());
    }
    let command = match order.project.as_str() {
        "ferry" => Command::Build(Crossing::Ferry),
        "lane" => Command::Build(Crossing::Lane),
        "causeway" => Command::Build(Crossing::Causeway),
        "bridge" => Command::Build(Crossing::Bridge),
        "homes" => Command::Homes,
        _ => return Err(ConnectError::invalid_argument("Unknown project")),
    };
    city.apply(command)
        .map_err(|e| ConnectError::failed_precondition(e.to_string()))
}
