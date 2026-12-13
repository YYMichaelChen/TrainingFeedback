use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::prescription::{ExercisePin, GuidancePin, StartingPosition};
use crate::storage::library::RemovalImpact;

// Both variants are linked into the executable. No lookup relative to a root or the process cwd.
type ImagePair = (&'static [u8], &'static [u8]);
static IMAGES: &[ImagePair] = include!(concat!(env!("OUT_DIR"), "/images.rs"));

#[derive(Deserialize)]
pub struct Family {
    pub key: String,
    pub name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub aliases: Vec<String>,
    pub category: ExerciseCategory,
    pub secondary_areas: Vec<String>,
    pub pin: ExercisePin,
    #[serde(default)]
    pub counting: String,
}

#[derive(Deserialize)]
pub struct Catalog {
    pub version: String,
    pub families: Vec<Family>,
    pub entries: Vec<Entry>,
}

pub fn bundled() -> Option<&'static Catalog> {
    static CATALOG: LazyLock<Option<Catalog>> = LazyLock::new(|| {
        serde_json::from_slice(include_bytes!(concat!(env!("OUT_DIR"), "/catalog.json"))).ok()
    });
    CATALOG.as_ref()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Size {
    Original,
    Thumbnail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExerciseOrigin {
    Bundled,
    Custom,
}

impl ExerciseOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bundled => "bundled",
            Self::Custom => "custom",
        }
    }

    pub fn from_db(value: &str) -> Result<Self, rusqlite::Error> {
        match value {
            "bundled" => Ok(Self::Bundled),
            "custom" => Ok(Self::Custom),
            _ => Err(rusqlite::Error::InvalidQuery),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExerciseCategory {
    Main,
    Supporting,
}

impl ExerciseCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Supporting => "supporting",
        }
    }

    pub fn from_db(value: &str) -> Result<Self, rusqlite::Error> {
        match value {
            "main" => Ok(Self::Main),
            "supporting" => Ok(Self::Supporting),
            _ => Err(rusqlite::Error::InvalidQuery),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ImageRef {
    Bundled { key: String, size: Size },
    Custom { handle: String },
    Frozen { handle: String },
    Unavailable { reason: &'static str },
}

impl ImageRef {
    pub fn unavailable() -> Self {
        Self::Unavailable {
            reason: "示意图不可用，仍可阅读文字指导。",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImpactCounts {
    pub plans: usize,
    pub sessions: usize,
    pub reviews: usize,
    pub variants: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub exercise_ref: String,
    pub name: String,
    pub primary_areas: Vec<String>,
    pub position: String,
    pub thumbnail: ImageRef,
    pub origin: ExerciseOrigin,
    pub category: ExerciseCategory,
    pub supporting: bool,
    pub version: u32,
    pub secondary_areas: Vec<String>,
    pub position_key: String,
    pub family_key: Option<String>,
    pub enabled: bool,
    pub reviewed: bool,
    pub removed: bool,
    pub eligible: bool,
    pub unavailable_reason: Option<String>,
    pub impact_counts: ImpactCounts,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    pub items: Vec<Card>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetSummary {
    pub path: String,
    pub sha256: String,
    pub caption: String,
    pub required: bool,
    pub available: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Detail {
    #[serde(flatten)]
    pub card: Card,
    pub original: ImageRef,
    pub caption: String,
    pub aliases: Vec<String>,
    pub counting: String,
    pub content_id: String,
    pub created_at: String,
    pub assets: Vec<AssetSummary>,
    pub impact: RemovalImpact,
    #[serde(flatten)]
    pub guidance: GuidancePin,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Search {
    pub root_token: String,
    pub query: String,
    pub area: Option<String>,
    pub cursor: Option<String>,
    pub limit: usize,
    #[serde(default)]
    pub position: Option<String>,
    #[serde(default)]
    pub family_key: Option<String>,
    #[serde(default)]
    pub origin: Option<ExerciseOrigin>,
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(default)]
    pub reviewed: Option<bool>,
    #[serde(default)]
    pub removed: Option<bool>,
}

#[derive(Debug)]
pub enum CatalogError {
    Invalid,
    Stale,
    Unavailable,
}

pub fn position_label(position: StartingPosition) -> &'static str {
    match position {
        StartingPosition::Supine => "仰卧",
        StartingPosition::Prone => "俯卧",
        StartingPosition::SideLying => "侧卧",
        StartingPosition::Quadruped => "四点支撑",
        StartingPosition::Seated => "坐姿",
        StartingPosition::Kneeling => "跪姿",
        StartingPosition::Standing => "站姿",
        StartingPosition::Mixed => "混合体位",
        StartingPosition::Unknown => "体位未注明",
    }
}

pub fn position_key(position: StartingPosition) -> &'static str {
    match position {
        StartingPosition::Supine => "supine",
        StartingPosition::Prone => "prone",
        StartingPosition::SideLying => "side_lying",
        StartingPosition::Quadruped => "quadruped",
        StartingPosition::Seated => "seated",
        StartingPosition::Kneeling => "kneeling",
        StartingPosition::Standing => "standing",
        StartingPosition::Mixed => "mixed",
        StartingPosition::Unknown => "unknown",
    }
}

pub fn position_from_key(key: &str) -> Option<StartingPosition> {
    Some(match key {
        "supine" => StartingPosition::Supine,
        "prone" => StartingPosition::Prone,
        "side_lying" => StartingPosition::SideLying,
        "quadruped" => StartingPosition::Quadruped,
        "seated" => StartingPosition::Seated,
        "kneeling" => StartingPosition::Kneeling,
        "standing" => StartingPosition::Standing,
        "mixed" => StartingPosition::Mixed,
        "unknown" => StartingPosition::Unknown,
        _ => return None,
    })
}

impl Catalog {
    pub fn entry(&self, reference: &str) -> Result<&Entry, CatalogError> {
        self.entries
            .iter()
            .find(|entry| entry.pin.content.sha256 == reference)
            .ok_or(CatalogError::Stale)
    }

    pub fn family_name(&self, key: &str) -> Option<&str> {
        self.families
            .iter()
            .find(|family| family.key == key)
            .map(|family| family.name.as_str())
    }

    pub fn image(&self, key: &str, size: Size) -> Result<&'static [u8], CatalogError> {
        let index = self
            .entries
            .iter()
            .position(|entry| {
                entry
                    .pin
                    .assets
                    .first()
                    .is_some_and(|asset| asset.sha256 == key && asset.is_usable())
            })
            .ok_or(CatalogError::Unavailable)?;
        let (original, thumbnail) = IMAGES.get(index).ok_or(CatalogError::Unavailable)?;
        Ok(match size {
            Size::Original => original,
            Size::Thumbnail => thumbnail,
        })
    }
}
