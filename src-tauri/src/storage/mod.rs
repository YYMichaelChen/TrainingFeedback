mod backup;
pub mod exchange;
mod history;
pub mod library;
pub mod plans;
mod root;
pub mod training;

use std::{fs::File, path::Path};

use rusqlite::{Connection, OpenFlags, params};
use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;

pub use root::{Candidate, Mode};

const FORMAT: &str = "training-feedback.desktop";
const FORMAT_VERSION: u32 = 1;
const SCHEMA: u32 = 3;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Marker {
    format: String,
    format_version: u32,
}

#[derive(Debug)]
pub enum RootError {
    Invalid,
    Empty,
    NotEmpty,
    Legacy,
    Unsupported,
    Incomplete,
    UnsafeLocation,
    Stale,
    Busy,
    Io,
}

impl From<std::io::Error> for RootError {
    fn from(_: std::io::Error) -> Self {
        Self::Io
    }
}

impl From<rusqlite::Error> for RootError {
    fn from(_: rusqlite::Error) -> Self {
        Self::Io
    }
}

type RootResult<T> = Result<T, RootError>;

pub struct Store {
    conn: Connection,
    // Only the most recent unfinished session; dropped on root switch.
    running: std::cell::RefCell<Option<crate::session::Session>>,
    // Keep the marker lease and Windows path handles until SQLite closes.
    _lease: [File; 3],
}
fn connect(path: &Path, immutable: bool) -> RootResult<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_NOFOLLOW | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = if immutable {
        // Read-only alone can still create -shm. Encode the entire path before adding options.
        let mut uri = Url::from_file_path(path).map_err(|_| RootError::UnsafeLocation)?;
        uri.set_query(Some("mode=ro&immutable=1"));
        Connection::open_with_flags(
            uri.as_str(),
            flags | OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
        )?
    } else {
        // No CREATE, including during initialization: the caller owns an exclusive new file.
        let conn = Connection::open_with_flags(path, flags | OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        if conn.is_readonly("main")? {
            return Err(RootError::Io);
        }
        conn
    };
    conn.execute_batch(
        "PRAGMA foreign_keys=ON; PRAGMA trusted_schema=OFF; PRAGMA temp_store=MEMORY;",
    )?;
    Ok(conn)
}

fn schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE desktop_identity (
        singleton INTEGER PRIMARY KEY CHECK(singleton = 1),
        format TEXT NOT NULL, format_version INTEGER NOT NULL,
        schema_version INTEGER NOT NULL, root_id TEXT NOT NULL
    ) STRICT;",
    )?;
    conn.execute_batch(include_str!("training.sql"))?;
    conn.execute_batch(include_str!("library.sql"))?;
    conn.execute_batch(include_str!("plans.sql"))
}

fn initialize(path: &Path) -> RootResult<()> {
    let mut conn = connect(path, false)?;
    let tx = conn.transaction()?;
    schema(&tx)?;
    tx.execute(
        "INSERT INTO desktop_identity VALUES (1, ?1, ?2, ?3, ?4)",
        params![FORMAT, FORMAT_VERSION, SCHEMA, Uuid::new_v4().to_string()],
    )?;
    tx.commit()?;
    Ok(())
}

// Exact schema only: reject missing constraints, extra triggers and missing tables.
fn definition(conn: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT replace(sql, char(13), '') FROM sqlite_schema WHERE sql IS NOT NULL AND name NOT GLOB 'sqlite_*' ORDER BY name")?;
    stmt.query_map([], |row| row.get(0))?.collect()
}

fn identity(conn: &Connection) -> RootResult<Uuid> {
    let sql = "SELECT root_id FROM desktop_identity WHERE singleton=1 AND format=?1
        AND format_version=?2 AND schema_version=?3 AND (SELECT count(*) FROM desktop_identity)=1
        AND EXISTS (SELECT 1 FROM sqlite_schema WHERE type='table' AND name='desktop_identity')";
    let id: String = conn
        .query_row(sql, params![FORMAT, FORMAT_VERSION, SCHEMA], |row| {
            row.get(0)
        })
        .map_err(|_| RootError::Unsupported)?;
    static EXPECTED: std::sync::LazyLock<RootResult<Vec<String>>> =
        std::sync::LazyLock::new(|| {
            let expected = Connection::open_in_memory()?;
            expected.execute_batch("PRAGMA foreign_keys=ON;")?;
            schema(&expected)?;
            Ok(definition(&expected)?)
        });
    if &definition(conn)? != EXPECTED.as_ref().map_err(|_| RootError::Io)? {
        return Err(RootError::Incomplete);
    }
    Uuid::parse_str(&id).map_err(|_| RootError::Unsupported)
}
