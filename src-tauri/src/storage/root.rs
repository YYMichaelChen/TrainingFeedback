use std::{
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read, Seek, Write},
    path::{Path, PathBuf},
};

use serde::Deserialize;
use tempfile::NamedTempFile;

use super::{
    FORMAT, FORMAT_VERSION, Marker, RootError, RootResult, Store, connect, identity, initialize,
};

pub(super) const MARKER: &str = "training-feedback-root.json";
pub(super) const DATABASE: &str = "desktop.sqlite3";

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Create,
    Open,
}

fn present(path: &Path) -> RootResult<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

fn check_layout(dir: &Path) -> RootResult<()> {
    for name in ["training_feedback.marker.json", "training_feedback.sqlite3"] {
        if present(&dir.join(name))? {
            return Err(RootError::Legacy);
        }
    }
    for name in [
        ".training-feedback-backup-incomplete",
        ".training-feedback-cleanup.json",
        ".training-feedback-incomplete",
        "desktop.sqlite3-journal",
        "desktop.sqlite3-shm",
        "desktop.sqlite3-wal",
    ] {
        if present(&dir.join(name))? {
            return Err(RootError::Incomplete);
        }
    }
    Ok(())
}

pub(super) fn location(path: &Path, config: &Path) -> RootResult<PathBuf> {
    if !path.is_absolute() {
        return Err(RootError::UnsafeLocation);
    }
    let dir = dunce::canonicalize(path)?;
    let exe = dunce::canonicalize(std::env::current_exe()?)?;
    let program = exe.parent().ok_or(RootError::UnsafeLocation)?;
    if !dir.is_dir()
        || dir.starts_with(program)
        || dir.starts_with(config)
        || config.starts_with(&dir)
    {
        return Err(RootError::UnsafeLocation);
    }
    for ancestor in dir.ancestors() {
        if present(&ancestor.join(".git"))? {
            return Err(RootError::UnsafeLocation);
        }
        if ancestor != dir
            && (present(&ancestor.join(MARKER))?
                || present(&ancestor.join("training_feedback.marker.json"))?)
        {
            return Err(RootError::UnsafeLocation);
        }
    }
    Ok(dir)
}

// On Windows keep directory and file names pinned (no FILE_SHARE_DELETE) through takeover.
pub(super) fn pin(path: &Path, directory: bool, create: bool) -> RootResult<File> {
    let mut options = OpenOptions::new();
    options.read(true).write(create).create_new(create);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const OPEN_REPARSE_POINT: u32 = 0x00200000;
        const BACKUP_SEMANTICS: u32 = 0x02000000;
        options
            .share_mode(if path.ends_with(MARKER) { 1 } else { 3 })
            .custom_flags(OPEN_REPARSE_POINT | if directory { BACKUP_SEMANTICS } else { 0 });
    }
    let file = options.open(path)?;
    let meta = file.metadata()?;
    if (directory && !meta.is_dir())
        || (!directory && !meta.is_file())
        || path.symlink_metadata()?.is_symlink()
    {
        return Err(RootError::UnsafeLocation);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0
            || (!directory && winapi_util::file::information(&file)?.number_of_links() != 1)
        {
            return Err(RootError::UnsafeLocation);
        }
    }
    Ok(file)
}

fn check_marker(mut file: &File) -> RootResult<()> {
    file.rewind()?;
    if file.metadata()?.len() > 4096 {
        return Err(RootError::Unsupported);
    }
    let marker: Marker = serde_json::from_reader(file).map_err(|_| RootError::Unsupported)?;
    if marker.format != FORMAT || marker.format_version != FORMAT_VERSION {
        return Err(RootError::Unsupported);
    }
    Ok(())
}

fn header(mut file: &File) -> RootResult<[u8; 100]> {
    let mut bytes = [0; 100];
    file.rewind()?;
    file.read_exact(&mut bytes)
        .map_err(|_| RootError::Incomplete)?;
    // Do not let the live connection enter WAL mode, even with no sidecars present yet.
    if &bytes[..16] != b"SQLite format 3\0" || bytes[18..20] != [1, 1] {
        return Err(RootError::Unsupported);
    }
    Ok(bytes)
}

// Cleanup belongs to creation only. Never remove a replacement or someone else's sidecar.
#[derive(Default)]
struct Created(Vec<(PathBuf, same_file::Handle)>);

impl Created {
    fn own(&mut self, path: &Path, file: &File) -> RootResult<()> {
        self.0.push((
            path.to_owned(),
            same_file::Handle::from_file(file.try_clone()?)?,
        ));
        Ok(())
    }
}

impl Drop for Created {
    fn drop(&mut self) {
        for (path, original) in self.0.drain(..).rev() {
            if same_file::Handle::from_path(&path).is_ok_and(|current| current == original) {
                drop(original);
                let _ = fs::remove_file(path);
            }
        }
    }
}

pub struct Candidate {
    store: Store,
    path: PathBuf,
    created: Created,
}

impl Candidate {
    pub fn prepare(path: &Path, mode: Mode, config: &Path) -> RootResult<Self> {
        let path = location(path, config)?;
        let dir = pin(&path, true, false)?;
        check_layout(&path)?;
        let marker_path = path.join(MARKER);
        let db_path = path.join(DATABASE);
        let empty = fs::read_dir(&path)?.next().transpose()?.is_none();
        let mut created = Created::default();
        let (marker, db) = match mode {
            Mode::Create => {
                if !empty {
                    return Err(RootError::NotEmpty);
                }
                let db = pin(&db_path, false, true)?;
                created.own(&db_path, &db)?;
                check_layout(&path)?;
                initialize(&db_path)?;
                db.sync_all()?;
                check_layout(&path)?;
                for entry in fs::read_dir(&path)? {
                    if entry?.file_name() != DATABASE {
                        return Err(RootError::NotEmpty);
                    }
                }
                let mut tmp = NamedTempFile::new_in(&path)?;
                serde_json::to_writer(
                    &mut tmp,
                    &Marker {
                        format: FORMAT.into(),
                        format_version: FORMAT_VERSION,
                    },
                )
                .map_err(|_| RootError::Io)?;
                tmp.flush()?;
                tmp.as_file().sync_all()?;
                let published = tmp
                    .persist_noclobber(&marker_path)
                    .map_err(|_| RootError::Io)?;
                let marker = File::open(&marker_path)?;
                if same_file::Handle::from_file(published)?
                    != same_file::Handle::from_file(marker.try_clone()?)?
                {
                    return Err(RootError::Stale);
                }
                created.own(&marker_path, &marker)?;
                (pin(&marker_path, false, false)?, db)
            }
            Mode::Open => {
                if empty {
                    return Err(RootError::Empty);
                }
                if !present(&marker_path)? {
                    return Err(if present(&db_path)? {
                        RootError::Incomplete
                    } else {
                        RootError::NotEmpty
                    });
                }
                let marker = pin(&marker_path, false, false)?;
                check_marker(&marker)?;
                if !present(&db_path)? {
                    return Err(RootError::Incomplete);
                }
                (marker, pin(&db_path, false, false)?)
            }
        };
        check_marker(&marker)?;
        let before = header(&db)?;
        let id = identity(&connect(&db_path, true)?)?;
        check_layout(&path)?;
        marker.try_lock().map_err(|_| RootError::Busy)?;
        if before != header(&db)? || location(&path, config)? != path {
            return Err(RootError::Stale);
        }
        let conn = connect(&db_path, false)?;
        if identity(&conn)? != id || header(&db)? != before {
            return Err(RootError::Stale);
        }
        check_layout(&path)?;
        let store = Store {
            conn,
            running: Default::default(),
            _lease: [dir, marker, db],
        };
        Ok(Self {
            store,
            path,
            created,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn accept(mut self) -> Store {
        self.created.0.clear();
        self.store
    }
}
