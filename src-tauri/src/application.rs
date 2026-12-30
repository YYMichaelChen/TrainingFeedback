use std::{
    fs::{self, File},
    io::ErrorKind,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;
use uuid::Uuid;

use crate::storage::{Candidate, Mode, RootError, Store};

#[derive(Clone, Serialize)]
#[serde(
    tag = "state",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum RootState {
    Unselected,
    Ready {
        root_token: String,
        display_name: String,
    },
}

impl RootState {
    fn token(&self) -> Option<&str> {
        match self {
            Self::Unselected => None,
            Self::Ready { root_token, .. } => Some(root_token),
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
    Keqing,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum WindowSize {
    #[serde(rename = "4k")]
    P4k,
    #[serde(rename = "1800p")]
    P1800,
    #[serde(rename = "1620p")]
    P1620,
    #[default]
    #[serde(rename = "2k")]
    P2k,
    #[serde(rename = "1296p")]
    P1296,
    #[serde(rename = "1152p")]
    P1152,
    #[serde(rename = "1080p")]
    P1080,
    #[serde(rename = "900p")]
    P900,
    #[serde(rename = "720p")]
    P720,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Preferences {
    pub theme: Theme,
    pub scale_percent: Option<u16>,
    #[serde(default)]
    pub window_size: WindowSize,
}

fn load<T: serde::de::DeserializeOwned>(path: PathBuf) -> Result<Option<T>, RootError> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    if file.metadata()?.len() > 128 * 1024 {
        return Err(RootError::Io);
    }
    serde_json::from_reader(file)
        .map(Some)
        .map_err(|_| RootError::Io)
}

fn save(config: &Path, name: &str, data: &impl Serialize) -> Result<(), RootError> {
    fs::create_dir_all(config)?;
    let mut tmp = NamedTempFile::new_in(config)?;
    serde_json::to_writer(&mut tmp, data).map_err(|_| RootError::Io)?;
    tmp.as_file().sync_all()?;
    tmp.persist(config.join(name)).map_err(|_| RootError::Io)?;
    Ok(())
}

use crate::storage::plans::{BuiltinPlan, PlanListItem};
#[derive(serde::Serialize)]
pub struct PlanIndex {
    plans: Vec<PlanListItem>,
    builtins: Vec<BuiltinPlan>,
}

pub struct Desktop {
    config: PathBuf,
    root: RootState,
    store: Option<Store>,
    recovery_attempted: bool,
    editing: bool,
}

impl Desktop {
    pub fn new(config: PathBuf) -> Self {
        Self {
            config,
            root: RootState::Unselected,
            store: None,
            recovery_attempted: false,
            editing: false,
        }
    }

    pub fn plan_index(
        &mut self,
        token: &str,
    ) -> Result<PlanIndex, crate::storage::training::StoreError> {
        let store = self
            .store(token)
            .map_err(|_| crate::storage::training::StoreError::StaleTarget)?;
        store.ensure_builtin_plans()?;
        Ok(PlanIndex {
            plans: store.list_plans()?,
            builtins: store.builtin_plans()?,
        })
    }

    pub fn backup(&mut self, token: &str, path: &Path) -> Result<(), RootError> {
        let config = self.config.clone();
        self.store(token)?.backup_to(path, &config)
    }

    pub fn preferences(&self) -> Result<Preferences, RootError> {
        let prefs: Preferences = load(self.config.join("preferences.json"))?.unwrap_or_default();
        Self::validate_preferences(&prefs)?;
        Ok(prefs)
    }

    fn validate_preferences(prefs: &Preferences) -> Result<(), RootError> {
        if prefs
            .scale_percent
            .is_some_and(|n| !(80..=200).contains(&n) || n % 10 != 0)
        {
            return Err(RootError::Invalid);
        }
        Ok(())
    }

    pub fn save_preferences(&self, prefs: &Preferences) -> Result<(), RootError> {
        Self::validate_preferences(prefs)?;
        save(&self.config, "preferences.json", prefs)
    }

    pub fn root_state(&mut self) -> Result<RootState, RootError> {
        if !self.recovery_attempted {
            self.recovery_attempted = true;
            if let Some(path) = load::<PathBuf>(self.config.join("last-root.json"))? {
                self.take_over(&path, Mode::Open, false)?;
            }
        }
        Ok(self.root.clone())
    }

    fn check_token(&self, expected: Option<&str>) -> Result<(), RootError> {
        if self.root.token() != expected {
            return Err(RootError::Stale);
        }
        Ok(())
    }

    pub fn store(&mut self, token: &str) -> Result<&mut Store, RootError> {
        self.check_token(Some(token))?;
        self.store.as_mut().ok_or(RootError::Stale)
    }

    pub fn set_editing(&mut self, token: &str, editing: bool) -> Result<(), RootError> {
        self.check_token(Some(token))?;
        self.editing = editing;
        Ok(())
    }

    pub fn check_switch(&self, expected: Option<&str>) -> Result<(), RootError> {
        self.check_token(expected)?;
        if self.editing
            || self
                .store
                .as_ref()
                .map(Store::has_open_session)
                .transpose()?
                .unwrap_or(false)
        {
            return Err(RootError::Busy);
        }
        Ok(())
    }

    pub fn select(
        &mut self,
        path: &Path,
        mode: Mode,
        expected: Option<&str>,
    ) -> Result<RootState, RootError> {
        self.check_switch(expected)?;
        self.take_over(path, mode, true)?;
        self.recovery_attempted = true;
        Ok(self.root.clone())
    }

    fn take_over(&mut self, path: &Path, mode: Mode, remember: bool) -> Result<(), RootError> {
        let candidate = Candidate::prepare(path, mode, &self.config)?;
        let display_name = candidate
            .path()
            .file_name()
            .ok_or(RootError::UnsafeLocation)?
            .to_string_lossy()
            .into_owned();
        let root = RootState::Ready {
            root_token: Uuid::new_v4().to_string(),
            display_name,
        };
        // Candidate already holds the live, reverified connection. No fallible work after publication.
        if remember {
            save(&self.config, "last-root.json", &candidate.path())?;
        }
        self.store = Some(candidate.accept());
        self.root = root;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_reopens_current_root_from_locator() {
        let sandbox = tempfile::tempdir().unwrap();
        let config = sandbox.path().join("config");
        let root = sandbox.path().join("训练 #1");
        fs::create_dir(&root).unwrap();
        Desktop::new(config.clone())
            .select(&root, Mode::Create, None)
            .unwrap();
        let mut restarted = Desktop::new(config);
        let RootState::Ready {
            display_name,
            root_token,
        } = restarted.root_state().unwrap()
        else {
            panic!("未从定位文件恢复数据目录");
        };
        assert_eq!(display_name, "训练 #1");
        let store = restarted.store(&root_token).unwrap();
        store.ensure_builtin_plans().unwrap();
        let plans = store.active_plans().unwrap();
        assert_eq!(plans.len(), 2);
        assert!(
            plans
                .iter()
                .any(|(_, name, _)| name.starts_with("臀腹普拉提"))
        );
        assert!(
            plans
                .iter()
                .any(|(_, name, _)| name.starts_with("臀腿普拉提"))
        );
    }
}
