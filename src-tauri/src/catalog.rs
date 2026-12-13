use std::{
    hash::{DefaultHasher, Hash, Hasher},
    sync::LazyLock,
};

use serde::{Deserialize, Serialize};

use crate::prescription::{ExercisePin, GuidancePin, StartingPosition};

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
    pub category: String,
    pub secondary_areas: Vec<String>,
    pub pin: ExercisePin,
    counting: String,
}

#[derive(Deserialize)]
pub struct Catalog {
    pub version: String,
    pub families: Vec<Family>,
    entries: Vec<Entry>,
}

pub fn bundled() -> Option<&'static Catalog> {
    static CATALOG: LazyLock<Option<Catalog>> = LazyLock::new(|| {
        serde_json::from_slice(include_bytes!(concat!(env!("OUT_DIR"), "/catalog.json"))).ok()
    });
    CATALOG.as_ref()
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Size {
    Original,
    Thumbnail,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ImageRef<'a> {
    Bundled { key: &'a str, size: Size },
    Custom { handle: &'a str },
    Frozen { handle: &'a str },
    Unavailable { reason: &'a str },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card<'a> {
    exercise_ref: &'a str,
    name: &'a str,
    primary_areas: &'a [String],
    position: &'static str,
    thumbnail: ImageRef<'a>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page<'a> {
    items: Vec<Card<'a>>,
    next_cursor: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Detail<'a> {
    #[serde(flatten)]
    card: Card<'a>,
    original: ImageRef<'a>,
    caption: &'a str,
    counting: &'a str,
    #[serde(flatten)]
    guidance: &'a GuidancePin,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Search {
    pub root_token: String,
    query: String,
    area: Option<String>,
    cursor: Option<String>,
    limit: usize,
}

#[derive(Debug)]
pub enum CatalogError {
    Invalid,
    Stale,
    Unavailable,
}

impl Entry {
    fn picture(&self, size: Size) -> ImageRef<'_> {
        match self.pin.assets.first() {
            Some(asset) if asset.is_usable() => ImageRef::Bundled {
                key: &asset.sha256,
                size,
            },
            _ => ImageRef::Unavailable {
                reason: "示意图不可用，仍可阅读文字指导。",
            },
        }
    }

    fn card(&self) -> Card<'_> {
        let position = match self.pin.classification.starting_position_class {
            StartingPosition::Supine => "仰卧",
            StartingPosition::Prone => "俯卧",
            StartingPosition::SideLying => "侧卧",
            StartingPosition::Quadruped => "四点支撑",
            StartingPosition::Seated => "坐姿",
            StartingPosition::Kneeling => "跪姿",
            StartingPosition::Standing => "站姿",
            StartingPosition::Mixed => "混合体位",
            StartingPosition::Unknown => "体位未注明",
        };
        Card {
            exercise_ref: &self.pin.content.sha256,
            name: &self.pin.name,
            primary_areas: &self.pin.body_areas,
            position,
            thumbnail: self.picture(Size::Thumbnail),
        }
    }
}

impl Catalog {
    pub fn list(&self, request: Search) -> Result<Page<'_>, CatalogError> {
        if !(1..=50).contains(&request.limit) {
            return Err(CatalogError::Invalid);
        }
        let query = request.query.trim().to_lowercase();
        let mut scope = DefaultHasher::new();
        (&self.version, &request.root_token, &query, &request.area).hash(&mut scope);
        let scope = scope.finish();
        let start = match request.cursor {
            None => 0,
            Some(cursor) => cursor
                .strip_prefix(&format!("{scope:x}:"))
                .and_then(|v| v.parse::<usize>().ok())
                .filter(|i| *i < self.entries.len())
                .ok_or(CatalogError::Stale)?,
        };
        let mut items = Vec::with_capacity(request.limit);
        let mut next_cursor = None;
        for (index, entry) in self.entries.iter().enumerate().skip(start) {
            if request
                .area
                .as_ref()
                .is_some_and(|a| !entry.pin.body_areas.contains(a))
            {
                continue;
            }
            if !query.is_empty()
                && !std::iter::once(&entry.pin.name)
                    .chain(&entry.aliases)
                    .any(|name| name.to_lowercase().contains(&query))
            {
                continue;
            }
            if items.len() == request.limit {
                next_cursor = Some(format!("{scope:x}:{index}"));
                break;
            }
            items.push(entry.card());
        }
        Ok(Page { items, next_cursor })
    }

    pub fn entry(&self, reference: &str) -> Result<&Entry, CatalogError> {
        self.entries
            .iter()
            .find(|entry| entry.pin.content.sha256 == reference)
            .ok_or(CatalogError::Stale)
    }

    pub fn detail(&self, reference: &str) -> Result<Detail<'_>, CatalogError> {
        let entry = self.entry(reference)?;
        Ok(Detail {
            card: entry.card(),
            original: entry.picture(Size::Original),
            caption: entry
                .pin
                .assets
                .first()
                .map_or("动作示意图", |asset| asset.caption.as_str()),
            counting: &entry.counting,
            guidance: &entry.pin.guidance,
        })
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
