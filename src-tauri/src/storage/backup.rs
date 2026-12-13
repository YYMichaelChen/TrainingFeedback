use super::{
    FORMAT, FORMAT_VERSION, Marker, RootError, Store, identity,
    root::{DATABASE, MARKER, location, pin},
};
use rusqlite::{Connection, backup::Backup};
use std::{fs, io::Write, path::Path, time::Duration};
use tempfile::NamedTempFile;

impl Store {
    pub fn backup_to(&self, path: &Path, config: &Path) -> Result<(), RootError> {
        let dest = location(path, config)?;
        let _lease = pin(&dest, true, false)?;
        if fs::read_dir(&dest)?.next().transpose()?.is_some() {
            return Err(RootError::NotEmpty);
        }
        let source = identity(&self.conn)?;
        let busy = dest.join(".training-feedback-backup-incomplete");
        let guard = NamedTempFile::new_in(&dest)?
            .persist_noclobber(&busy)
            .map_err(|_| RootError::Busy)?;
        guard.sync_all()?;
        let db = NamedTempFile::new_in(&dest)?;
        {
            let mut copy = Connection::open_with_flags(
                db.path(),
                rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE
                    | rusqlite::OpenFlags::SQLITE_OPEN_NOFOLLOW,
            )?;
            // Original images, review attachments and plan originals all live in this snapshot.
            Backup::new(&self.conn, &mut copy)?.run_to_completion(256, Duration::ZERO, None)?;
            if identity(&copy)? != source {
                return Err(RootError::Incomplete);
            }
            copy.close().map_err(|_| RootError::Io)?;
        }
        db.as_file().sync_all()?;
        let mut marker = NamedTempFile::new_in(&dest)?;
        serde_json::to_writer(
            &mut marker,
            &Marker {
                format: FORMAT.into(),
                format_version: FORMAT_VERSION,
            },
        )
        .map_err(|_| RootError::Io)?;
        marker.flush()?;
        marker.as_file().sync_all()?;
        db.persist_noclobber(dest.join(DATABASE))
            .map_err(|_| RootError::Io)?;
        marker
            .persist_noclobber(dest.join(MARKER))
            .map_err(|_| RootError::Io)?;
        if same_file::Handle::from_file(guard)? != same_file::Handle::from_path(&busy)? {
            return Err(RootError::Stale);
        }
        fs::remove_file(busy)?;
        Ok(())
    }
}
