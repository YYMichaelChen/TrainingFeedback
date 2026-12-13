use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Cursor;

use chrono::{DateTime, Utc};
use image::ImageFormat;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::Store;
use super::training::{StoreError, StoreResult};
use crate::catalog::{
    AssetSummary, Card, Detail, ExerciseCategory, ExerciseOrigin, ImageRef, ImpactCounts, Page,
    Search, Size, bundled, position_from_key, position_key, position_label,
};
use crate::prescription::{
    AssetAvailability, AssetPin, ExercisePin, ExerciseRef, ExerciseSource, GuidancePin,
    StartingPosition, VariantRole,
};

const MAX_IMAGE_BYTES: usize = 16 * 1024 * 1024;
const MAX_IMAGES_PER_EXERCISE: usize = 4;
const MAX_ATTACHMENT_BYTES: usize = 8 * 1024 * 1024;
const MAX_NAME_LEN: usize = 120;
const MAX_ALIAS_LEN: usize = 80;
const MAX_IMAGE_DIMENSION: u32 = 16_384;
const MISSING_IMAGE_REASON: &str = "示意图不可用，仍可阅读文字指导。";

fn format_ts(value: DateTime<Utc>) -> String {
    value.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

fn sha256_hex(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn sort_json(value: &mut Value) {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<_> = std::mem::take(map).into_iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            for (key, mut item) in entries {
                sort_json(&mut item);
                map.insert(key, item);
            }
        }
        Value::Array(items) => {
            for item in items {
                sort_json(item);
            }
        }
        _ => {}
    }
}

fn canonical_hash<T: Serialize>(value: &T) -> StoreResult<String> {
    let mut json = serde_json::to_value(value)?;
    sort_json(&mut json);
    Ok(sha256_hex(&serde_json::to_vec(&json)?))
}

fn is_stable_key(value: &str) -> bool {
    let bytes = value.as_bytes();
    (1..=128).contains(&bytes.len())
        && bytes[0].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|&byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-'))
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn clean_aliases(aliases: Vec<String>) -> StoreResult<Vec<String>> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for alias in aliases {
        let trimmed = alias.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.chars().count() > MAX_ALIAS_LEN {
            return Err(StoreError::Domain("别名过长，请控制在 80 个字以内。"));
        }
        if seen.insert(trimmed.to_lowercase()) {
            result.push(trimmed.to_owned());
        }
    }
    Ok(result)
}

// ---------------------------------------------------------------------------
// View models & inputs
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LibraryActionKind {
    Removal,
    Restore,
}

impl LibraryActionKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Removal => "removal",
            Self::Restore => "restore",
        }
    }

    fn from_db(value: &str) -> Result<Self, rusqlite::Error> {
        match value {
            "removal" => Ok(Self::Removal),
            "restore" => Ok(Self::Restore),
            _ => Err(rusqlite::Error::InvalidQuery),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LibraryRequestStatus {
    Requested,
    Reviewed,
    Approved,
    Applied,
    Rejected,
    Cancelled,
}

impl LibraryRequestStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Requested => "requested",
            Self::Reviewed => "reviewed",
            Self::Approved => "approved",
            Self::Applied => "applied",
            Self::Rejected => "rejected",
            Self::Cancelled => "cancelled",
        }
    }

    fn from_db(value: &str) -> Result<Self, rusqlite::Error> {
        match value {
            "requested" => Ok(Self::Requested),
            "reviewed" => Ok(Self::Reviewed),
            "approved" => Ok(Self::Approved),
            "applied" => Ok(Self::Applied),
            "rejected" => Ok(Self::Rejected),
            "cancelled" => Ok(Self::Cancelled),
            _ => Err(rusqlite::Error::InvalidQuery),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewConclusion {
    Approved,
    InsufficientInformation,
    Rejected,
}

impl ReviewConclusion {
    fn as_str(self) -> &'static str {
        match self {
            Self::Approved => "approved",
            Self::InsufficientInformation => "insufficient_information",
            Self::Rejected => "rejected",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewStatus {
    Approved,
    InsufficientInformation,
    Rejected,
    Revoked,
}

impl ReviewStatus {
    fn from_db(value: &str) -> Result<Self, rusqlite::Error> {
        match value {
            "approved" => Ok(Self::Approved),
            "insufficient_information" => Ok(Self::InsufficientInformation),
            "rejected" => Ok(Self::Rejected),
            "revoked" => Ok(Self::Revoked),
            _ => Err(rusqlite::Error::InvalidQuery),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CustomImageInput {
    pub caption: String,
    pub required: bool,
    #[serde(default)]
    pub png_bytes: Vec<u8>,
    #[serde(default)]
    pub existing_asset_sha256: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CustomExerciseInput {
    pub expected_ref: Option<String>,
    pub exercise_key: Option<String>,
    pub name: String,
    pub aliases: Vec<String>,
    pub category: ExerciseCategory,
    pub primary_areas: Vec<String>,
    pub secondary_areas: Vec<String>,
    pub family_key: Option<String>,
    pub family_name: Option<String>,
    pub variant_role: VariantRole,
    pub parent_exercise_ref: Option<ExerciseRef>,
    pub starting_position_class: StartingPosition,
    pub guidance: GuidancePin,
    pub counting: String,
    pub images: Vec<CustomImageInput>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImpactPlan {
    pub plan_id: String,
    pub revision_id: String,
    pub name: String,
    pub status: String,
    pub revision_number: u32,
    pub occurrences: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImpactSession {
    pub session_id: String,
    pub plan_name: String,
    pub training_date: String,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImpactReview {
    pub review_id: String,
    pub conclusion: String,
    pub reviewer: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImpactVariant {
    pub exercise_ref: String,
    pub name: String,
    pub origin: ExerciseOrigin,
    pub enabled: bool,
    pub removed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemovalImpact {
    pub plans: Vec<ImpactPlan>,
    pub sessions: Vec<ImpactSession>,
    pub reviews: Vec<ImpactReview>,
    pub variants: Vec<ImpactVariant>,
    pub exports: u64,
    pub hash: String,
}

impl RemovalImpact {
    pub fn counts(&self) -> ImpactCounts {
        ImpactCounts {
            plans: self.plans.len(),
            sessions: self.sessions.len(),
            reviews: self.reviews.len(),
            variants: self.variants.len(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseVersionSummary {
    pub exercise_ref: String,
    pub version: u32,
    pub created_at: String,
    pub enabled: bool,
    pub reviewed: bool,
    pub removed: bool,
    pub eligible: bool,
    pub unavailable_reason: Option<String>,
    pub impact_counts: ImpactCounts,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseVersions {
    pub exercise_key: String,
    pub items: Vec<ExerciseVersionSummary>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AreaFacet {
    pub name: String,
    pub count: usize,
    pub primary_count: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionFacet {
    pub key: String,
    pub label: String,
    pub count: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilyFacet {
    pub key: String,
    pub name: String,
    pub count: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseFacets {
    pub areas: Vec<AreaFacet>,
    pub positions: Vec<PositionFacet>,
    pub families: Vec<FamilyFacet>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemovalPreview {
    pub action: LibraryActionKind,
    pub targets: Vec<ExerciseVersionSummary>,
    pub impact: RemovalImpact,
    pub issues: Vec<String>,
    pub can_request: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestTargetSummary {
    pub exercise_ref: String,
    pub name: String,
    pub version: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryRequestEvent {
    pub kind: LibraryRequestStatus,
    pub occurred_at: String,
    pub note: String,
    pub impact_hash: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryRequestSummary {
    pub id: String,
    pub action: LibraryActionKind,
    pub status: LibraryRequestStatus,
    pub reason: String,
    pub occurred_at: Option<String>,
    pub requested_at: String,
    pub applied_at: Option<String>,
    pub targets: Vec<RequestTargetSummary>,
    pub impact: RemovalImpact,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryRequestDetail {
    #[serde(flatten)]
    pub summary: LibraryRequestSummary,
    pub events: Vec<LibraryRequestEvent>,
    pub current_impact: RemovalImpact,
    pub impact_changed: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReviewAttachmentInput {
    pub file_name: String,
    pub data: Vec<u8>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReviewInput {
    pub exercise_ref: String,
    pub conclusion: ReviewConclusion,
    pub reviewer: String,
    pub occurred_at: Option<String>,
    pub response_text: String,
    pub attachment: Option<ReviewAttachmentInput>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseReviewRecord {
    pub id: String,
    pub exercise_ref: String,
    pub conclusion: String,
    pub status: ReviewStatus,
    pub reviewer: String,
    pub occurred_at: Option<String>,
    pub confirmed_at: String,
    pub response_text: String,
    pub attachment_name: Option<String>,
    pub attachment_sha256: Option<String>,
    pub revoked_at: Option<String>,
    pub revoke_reason: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryAuditEntry {
    pub id: String,
    pub occurred_at: String,
    pub action: String,
    pub exercise_key: Option<String>,
    pub exercise_ref: Option<String>,
    pub request_id: Option<String>,
    pub review_id: Option<String>,
    pub summary: String,
    pub details_json: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryAuditPage {
    pub items: Vec<LibraryAuditEntry>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AuditExportFormat {
    Json,
    Csv,
    Markdown,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditTable {
    pub name: String,
    pub title: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryAuditExport {
    pub format: AuditExportFormat,
    pub file_name: String,
    pub mime_type: String,
    pub text: String,
    pub tables: Vec<AuditTable>,
}

// ---------------------------------------------------------------------------
// Internal version projection
// ---------------------------------------------------------------------------

struct VersionRecord {
    content_sha256: String,
    exercise_key: String,
    origin: ExerciseOrigin,
    category: ExerciseCategory,
    aliases: Vec<String>,
    secondary_areas: Vec<String>,
    pin: ExercisePin,
    enabled: bool,
    reviewed: bool,
    removed_at: Option<String>,
    created_at: String,
}

impl VersionRecord {
    fn unavailable_reason(&self) -> Option<String> {
        if self.removed_at.is_some() {
            return Some("该动作版本已移除，不能用于新计划或训练。".to_owned());
        }
        if !self.pin.text_complete() {
            return Some("指导文字尚未完整，补全后才能启用或选用。".to_owned());
        }
        if !self.pin.images_valid() {
            return Some(MISSING_IMAGE_REASON.to_owned());
        }
        None
    }

    fn eligible(&self) -> bool {
        self.removed_at.is_none() && self.pin.text_complete() && self.pin.images_valid()
    }

    fn content_pin(&self) -> ExercisePin {
        let mut pin = self.pin.clone();
        pin.enabled = false;
        pin.reviewed = false;
        pin
    }

    fn summary(&self, impact: ImpactCounts) -> ExerciseVersionSummary {
        ExerciseVersionSummary {
            exercise_ref: self.content_sha256.clone(),
            version: self.pin.content.version,
            created_at: self.created_at.clone(),
            enabled: self.enabled && self.removed_at.is_none(),
            reviewed: self.reviewed && self.removed_at.is_none(),
            removed: self.removed_at.is_some(),
            eligible: self.eligible(),
            unavailable_reason: self.unavailable_reason(),
            impact_counts: impact,
        }
    }

    fn picture(&self, size: Size, frozen: bool) -> ImageRef {
        let Some(asset) = self.pin.assets.first().filter(|asset| asset.is_usable()) else {
            return ImageRef::unavailable();
        };
        if frozen {
            return ImageRef::Frozen {
                handle: asset.sha256.clone(),
            };
        }
        match self.origin {
            ExerciseOrigin::Bundled => {
                if bundled()
                    .and_then(|c| c.image(&asset.sha256, size).ok())
                    .is_some()
                {
                    ImageRef::Bundled {
                        key: asset.sha256.clone(),
                        size,
                    }
                } else {
                    ImageRef::unavailable()
                }
            }
            ExerciseOrigin::Custom => ImageRef::Custom {
                handle: asset.sha256.clone(),
            },
        }
    }

    fn card(&self, impact: ImpactCounts) -> Card {
        let position = self.pin.classification.starting_position_class;
        Card {
            exercise_ref: self.content_sha256.clone(),
            name: self.pin.name.clone(),
            primary_areas: self.pin.body_areas.clone(),
            position: position_label(position).to_owned(),
            thumbnail: self.picture(Size::Thumbnail, false),
            origin: self.origin,
            category: self.category,
            supporting: self.pin.supporting,
            version: self.pin.content.version,
            secondary_areas: self.secondary_areas.clone(),
            position_key: position_key(position).to_owned(),
            family_key: self.pin.classification.family_key.clone(),
            enabled: self.enabled && self.removed_at.is_none(),
            reviewed: self.reviewed && self.removed_at.is_none(),
            removed: self.removed_at.is_some(),
            eligible: self.eligible(),
            unavailable_reason: self.unavailable_reason(),
            impact_counts: impact,
        }
    }
}

const VERSION_SELECT: &str = "\
    SELECT content_sha256, exercise_key, origin, category, aliases_json, secondary_areas_json, \
    pin_json, enabled, reviewed, removed_at, created_at FROM library_version";

fn read_version_row(row: &Row<'_>) -> rusqlite::Result<VersionRecord> {
    let origin = ExerciseOrigin::from_db(&row.get::<_, String>(2)?)?;
    let category = ExerciseCategory::from_db(&row.get::<_, String>(3)?)?;
    let mut pin: ExercisePin = serde_json::from_str(&row.get::<_, String>(6)?)
        .map_err(|_| rusqlite::Error::InvalidQuery)?;
    let enabled = row.get::<_, bool>(7)?;
    let reviewed = row.get::<_, bool>(8)?;
    let removed_at = row.get::<_, Option<String>>(9)?;
    pin.enabled = enabled && removed_at.is_none();
    pin.reviewed = reviewed && removed_at.is_none();
    Ok(VersionRecord {
        content_sha256: row.get(0)?,
        exercise_key: row.get(1)?,
        origin,
        category,
        aliases: serde_json::from_str(&row.get::<_, String>(4)?)
            .map_err(|_| rusqlite::Error::InvalidQuery)?,
        secondary_areas: serde_json::from_str(&row.get::<_, String>(5)?)
            .map_err(|_| rusqlite::Error::InvalidQuery)?,
        pin,
        enabled,
        reviewed,
        removed_at,
        created_at: row.get(10)?,
    })
}

fn bundled_record(entry: &crate::catalog::Entry) -> VersionRecord {
    let mut pin = entry.pin.clone();
    pin.enabled = false;
    pin.reviewed = false;
    pin.supporting = entry.category != ExerciseCategory::Main;
    VersionRecord {
        content_sha256: pin.content.sha256.clone(),
        exercise_key: pin.exercise_ref.key.clone(),
        origin: ExerciseOrigin::Bundled,
        category: entry.category,
        aliases: entry.aliases.clone(),
        secondary_areas: entry.secondary_areas.clone(),
        pin,
        enabled: false,
        reviewed: false,
        removed_at: None,
        created_at: String::new(),
    }
}

fn load_version(conn: &Connection, reference: &str) -> StoreResult<Option<VersionRecord>> {
    if let Some(record) = conn
        .query_row(
            &format!("{VERSION_SELECT} WHERE content_sha256 = ?1"),
            [reference],
            read_version_row,
        )
        .optional()?
    {
        return Ok(Some(record));
    }
    Ok(bundled()
        .and_then(|catalog| catalog.entry(reference).ok())
        .map(bundled_record))
}

fn load_latest_version(
    conn: &Connection,
    exercise_key: &str,
) -> StoreResult<Option<VersionRecord>> {
    let custom = conn
        .query_row(
            &format!("{VERSION_SELECT} WHERE exercise_key = ?1 ORDER BY version DESC LIMIT 1"),
            [exercise_key],
            read_version_row,
        )
        .optional()?;
    if custom.is_some() {
        return Ok(custom);
    }
    Ok(bundled()
        .and_then(|catalog| {
            catalog
                .entries
                .iter()
                .filter(|entry| entry.pin.exercise_ref.key == exercise_key)
                .max_by_key(|entry| entry.pin.content.version)
        })
        .map(bundled_record))
}

fn table_exists(conn: &Connection, name: &str) -> StoreResult<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = ?1)",
        [name],
        |row| row.get(0),
    )
    .map_err(StoreError::from)
}

fn root_scope(conn: &Connection) -> StoreResult<String> {
    conn.query_row(
        "SELECT root_id FROM desktop_identity WHERE singleton = 1",
        [],
        |row| row.get(0),
    )
    .map_err(StoreError::from)
}

fn ensure_version_row(conn: &Connection, record: &VersionRecord, now: &str) -> StoreResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO library_version \
         (content_sha256, exercise_key, origin, content_id, version, category, aliases_json, secondary_areas_json, pin_json, enabled, reviewed, removed_at, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0, 0, NULL, ?10)",
        params![
            record.content_sha256,
            record.exercise_key,
            record.origin.as_str(),
            record.pin.content.id,
            record.pin.content.version,
            record.category.as_str(),
            serde_json::to_string(&record.aliases)?,
            serde_json::to_string(&record.secondary_areas)?,
            serde_json::to_string(&record.content_pin())?,
            if record.created_at.is_empty() { now } else { &record.created_at },
        ],
    )?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Asset verification & eligibility / freezing
// ---------------------------------------------------------------------------

struct VerifiedImage {
    sha256: String,
    width: u32,
    height: u32,
    thumbnail: Vec<u8>,
}

fn decode_png(bytes: &[u8]) -> StoreResult<VerifiedImage> {
    if bytes.is_empty() || bytes.len() > MAX_IMAGE_BYTES {
        return Err(StoreError::Domain(
            "每张示意图不能超过 16 MiB，请压缩后再上传。",
        ));
    }
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(StoreError::Domain(
            "仅支持 PNG 格式的示意图，请转换后重试。",
        ));
    }
    let image = image::load_from_memory_with_format(bytes, ImageFormat::Png)
        .map_err(|_| StoreError::Domain("示意图无法解码或文件已损坏，请更换图片。"))?;
    let (width, height) = (image.width(), image.height());
    if width == 0 || height == 0 || width > MAX_IMAGE_DIMENSION || height > MAX_IMAGE_DIMENSION {
        return Err(StoreError::Domain("示意图尺寸无效或过大，请更换图片。"));
    }
    let mut thumbnail = Vec::new();
    image
        .thumbnail(320, 320)
        .write_to(&mut Cursor::new(&mut thumbnail), ImageFormat::Png)
        .map_err(|_| StoreError::Domain("生成示意图缩略图失败，请更换图片。"))?;
    Ok(VerifiedImage {
        sha256: sha256_hex(bytes),
        width,
        height,
        thumbnail,
    })
}

fn verify_custom_asset(conn: &Connection, asset: &AssetPin) -> StoreResult<()> {
    let Some((bytes, width, height)) = conn
        .query_row(
            "SELECT bytes, width, height FROM library_asset WHERE sha256 = ?1",
            [&asset.sha256],
            |row| {
                Ok((
                    row.get::<_, Vec<u8>>(0)?,
                    row.get::<_, u32>(1)?,
                    row.get::<_, u32>(2)?,
                ))
            },
        )
        .optional()?
    else {
        return Err(StoreError::Domain(
            "动作示意图在数据目录中缺失，无法启用或使用。",
        ));
    };
    if width == 0
        || height == 0
        || bytes.len() > MAX_IMAGE_BYTES
        || sha256_hex(&bytes) != asset.sha256
        || !bytes.starts_with(b"\x89PNG\r\n\x1a\n")
    {
        return Err(StoreError::Domain(
            "动作示意图指纹或尺寸校验失败，原数据已保留。",
        ));
    }
    let decoded = image::load_from_memory_with_format(&bytes, ImageFormat::Png)
        .map_err(|_| StoreError::Domain("动作示意图无法解码，无法启用或使用。"))?;
    if decoded.width() != width
        || decoded.height() != height
        || decoded.width() == 0
        || decoded.height() == 0
    {
        return Err(StoreError::Domain(
            "动作示意图尺寸与记录不符，无法启用或使用。",
        ));
    }
    Ok(())
}

fn verify_pin_images(
    conn: &Connection,
    pin: &ExercisePin,
    origin: ExerciseOrigin,
) -> StoreResult<()> {
    if !pin.images_valid() {
        return Err(StoreError::Domain(
            "动作缺少有效的必需示意图，请先补全图片。",
        ));
    }
    match origin {
        ExerciseOrigin::Bundled => {
            let catalog = bundled().ok_or(StoreError::Domain("内置动作资源加载失败。"))?;
            for asset in pin.assets.iter().filter(|asset| asset.is_usable()) {
                catalog
                    .image(&asset.sha256, Size::Original)
                    .map_err(|_| StoreError::Domain("内置示意图资源不可用，无法启用或使用。"))?;
            }
            Ok(())
        }
        ExerciseOrigin::Custom => {
            for asset in pin.assets.iter().filter(|asset| asset.is_usable()) {
                verify_custom_asset(conn, asset)?;
            }
            Ok(())
        }
    }
}

/// Validates that the exact version (`content.sha256`) is currently enabled, not removed,
/// text-complete and image-valid, and optionally freezes its pin and deduped assets inside
/// the caller's transaction (`freeze = true`).
pub fn eligible_pin(conn: &Connection, reference: &str, freeze: bool) -> StoreResult<ExercisePin> {
    let record = load_version(conn, reference)?
        .ok_or(StoreError::NotFound("找不到指定的动作版本，请重新选择。"))?;
    if record.removed_at.is_some() {
        return Err(StoreError::Domain(
            "该动作版本已移除，不能用于新计划或训练。",
        ));
    }
    if !record.enabled {
        return Err(StoreError::Domain(
            "该动作版本尚未启用，请先在动作库中启用。",
        ));
    }
    if !record.pin.text_complete() {
        return Err(StoreError::Domain(
            "该动作版本的指导文字不完整，请补全后再使用。",
        ));
    }
    verify_pin_images(conn, &record.pin, record.origin)?;
    let mut pin = record.pin;
    pin.enabled = true;
    pin.reviewed = record.reviewed;
    if freeze {
        let now = format_ts(Utc::now());
        if record.origin == ExerciseOrigin::Bundled {
            let catalog = bundled().ok_or(StoreError::Domain("内置动作资源加载失败。"))?;
            for asset in pin.assets.iter().filter(|asset| asset.is_usable()) {
                let original = catalog
                    .image(&asset.sha256, Size::Original)
                    .map_err(|_| StoreError::Domain("内置示意图资源不可用，无法冻结。"))?;
                let verified = decode_png(original)?;
                if verified.sha256 != asset.sha256 {
                    return Err(StoreError::Domain("内置示意图指纹校验失败，无法冻结。"));
                }
                conn.execute(
                    "INSERT OR IGNORE INTO library_asset (sha256, bytes, thumbnail, width, height, created_at) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        verified.sha256,
                        original,
                        verified.thumbnail,
                        verified.width,
                        verified.height,
                        now,
                    ],
                )?;
            }
        }
        conn.execute(
            "INSERT OR IGNORE INTO library_frozen_pin (content_sha256, pin_json, frozen_at) VALUES (?1, ?2, ?3)",
            params![reference, serde_json::to_string(&pin)?, now],
        )?;
        for asset in pin.assets.iter().filter(|asset| asset.is_usable()) {
            conn.execute(
                "INSERT OR IGNORE INTO library_frozen_asset (content_sha256, asset_sha256) VALUES (?1, ?2)",
                params![reference, asset.sha256],
            )?;
        }
    }
    Ok(pin)
}

/// Returns the original PNG bytes of an image frozen for at least one plan/session pin,
/// re-checking its SHA-256 fingerprint.
pub fn frozen_image(conn: &Connection, hash: &str) -> StoreResult<Vec<u8>> {
    if !is_sha256(hash) {
        return Err(StoreError::Domain("图片指纹格式不正确。"));
    }
    let bytes: Vec<u8> = conn
        .query_row(
            "SELECT a.bytes FROM library_frozen_asset fa \
             JOIN library_asset a ON a.sha256 = fa.asset_sha256 WHERE fa.asset_sha256 = ?1",
            [hash],
            |row| row.get(0),
        )
        .optional()?
        .ok_or(StoreError::NotFound(
            "找不到冻结的示意图，请检查动作库或历史记录。",
        ))?;
    if sha256_hex(&bytes) != hash {
        return Err(StoreError::Domain("冻结示意图指纹校验失败，原数据已保留。"));
    }
    Ok(bytes)
}

pub fn library_image(store: &Store, kind: &str, handle: &str, size: Size) -> StoreResult<Vec<u8>> {
    match kind {
        "frozen" if size == Size::Original => frozen_image(&store.conn, handle),
        "frozen" => {
            let bytes = frozen_image(&store.conn, handle)?;
            decode_png(&bytes).map(|image| image.thumbnail)
        }
        "custom" => {
            if !is_sha256(handle) {
                return Err(StoreError::Domain("图片指纹格式不正确。"));
            }
            let exists: bool = store.conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM library_version_asset WHERE asset_sha256 = ?1)",
                [handle],
                |row| row.get(0),
            )?;
            if !exists {
                return Err(StoreError::NotFound("找不到自定义示意图，请刷新动作库。"));
            }
            match size {
                Size::Original => {
                    let (bytes, sha256): (Vec<u8>, String) = store.conn.query_row(
                        "SELECT bytes, sha256 FROM library_asset WHERE sha256 = ?1",
                        [handle],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )?;
                    if sha256_hex(&bytes) != sha256 {
                        return Err(StoreError::Domain(
                            "自定义示意图指纹校验失败，原数据已保留。",
                        ));
                    }
                    Ok(bytes)
                }
                Size::Thumbnail => store
                    .conn
                    .query_row(
                        "SELECT thumbnail FROM library_asset WHERE sha256 = ?1",
                        [handle],
                        |row| row.get(0),
                    )
                    .map_err(StoreError::from),
            }
        }
        _ => Err(StoreError::Domain("不支持的图片类型。")),
    }
}

// ---------------------------------------------------------------------------
// Custom exercises, enable/select, versions, aliases
// ---------------------------------------------------------------------------

pub fn save_custom_exercise(
    store: &Store,
    input: CustomExerciseInput,
    now: DateTime<Utc>,
) -> StoreResult<Detail> {
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_LEN {
        return Err(StoreError::Domain("请填写动作名称（不超过 120 个字）。"));
    }
    if input.images.len() > MAX_IMAGES_PER_EXERCISE {
        return Err(StoreError::Domain("每个动作最多保留 4 张 PNG 示意图。"));
    }
    if input.primary_areas.is_empty()
        || input
            .primary_areas
            .iter()
            .any(|area| area.trim().is_empty())
        || input
            .secondary_areas
            .iter()
            .any(|area| area.trim().is_empty())
    {
        return Err(StoreError::Domain(
            "请至少选择一个主要部位，部位名称不能为空。",
        ));
    }
    let aliases = clean_aliases(input.aliases.clone())?;
    if let Some(key) = &input.exercise_key {
        if !is_stable_key(key) {
            return Err(StoreError::Domain("自定义动作标识无效，请重新创建。"));
        }
    }
    if let Some(family_key) = &input.family_key {
        if !is_stable_key(family_key) {
            return Err(StoreError::Domain("动作族标识无效，请重新选择动作族。"));
        }
    }
    if let Some(parent) = &input.parent_exercise_ref {
        if !is_stable_key(&parent.key) {
            return Err(StoreError::Domain("上级动作标识无效，请重新选择。"));
        }
    }

    let tx = store.begin_immediate()?;
    let previous = match &input.exercise_key {
        None => None,
        Some(key) => {
            let record = load_latest_version(&tx, key)?;
            if let Some(record) = &record {
                if record.origin != ExerciseOrigin::Custom {
                    return Err(StoreError::Domain(
                        "内置动作不能直接修改，请另存为自定义动作。",
                    ));
                }
            }
            record
        }
    };
    if previous.as_ref().map(|p| p.content_sha256.as_str()) != input.expected_ref.as_deref()
        || (previous.is_none() && input.exercise_key.is_some())
    {
        return Err(StoreError::StaleTarget);
    }
    let exercise_key = input
        .exercise_key
        .clone()
        .unwrap_or_else(|| format!("custom.{}", Uuid::new_v4()));
    let version = previous
        .as_ref()
        .map(|record| record.pin.content.version + 1)
        .unwrap_or(1);
    let timestamp = format_ts(now);

    let family_key = match input.variant_role {
        VariantRole::Standalone => {
            if input.parent_exercise_ref.is_some() {
                return Err(StoreError::Domain("独立动作不能设置上级动作。"));
            }
            None
        }
        VariantRole::Base | VariantRole::Variant => {
            let key = input
                .family_key
                .clone()
                .ok_or(StoreError::Domain("请选择动作所属的动作族。"))?;
            if let Some(parent) = &input.parent_exercise_ref {
                if input.variant_role == VariantRole::Base {
                    return Err(StoreError::Domain("动作族基础动作不能设置上级动作。"));
                }
                let parent_record = load_latest_version(&tx, &parent.key)?
                    .ok_or(StoreError::Domain("找不到上级动作，请重新选择。"))?;
                let source_matches = matches!(
                    (parent.source, parent_record.origin),
                    (ExerciseSource::Bundled, ExerciseOrigin::Bundled)
                        | (ExerciseSource::Custom, ExerciseOrigin::Custom)
                );
                if !source_matches || parent_record.exercise_key == exercise_key {
                    return Err(StoreError::Domain(
                        "上级动作来源无效或指向动作自身，请重新选择。",
                    ));
                }
            }
            let family_name = input
                .family_name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or(&key);
            tx.execute(
                "INSERT OR IGNORE INTO library_family (key, name, created_at) VALUES (?1, ?2, ?3)",
                params![key, family_name, timestamp],
            )?;
            Some(key)
        }
    };

    let variant_order: u32 = match input.variant_role {
        VariantRole::Standalone => 1,
        _ => {
            let next: i64 = tx.query_row(
                "SELECT COALESCE(MAX(CAST(json_extract(pin_json, '$.classification.variantOrder') AS INTEGER)), 0) + 1 \
                 FROM library_version WHERE json_extract(pin_json, '$.classification.familyKey') = ?1",
                params![family_key],
                |row| row.get(0),
            )?;
            let bundled_next = bundled()
                .map(|catalog| {
                    catalog
                        .entries
                        .iter()
                        .filter(|entry| {
                            entry.pin.classification.family_key.as_deref() == family_key.as_deref()
                        })
                        .map(|entry| entry.pin.classification.variant_order)
                        .max()
                        .unwrap_or(0) as i64
                        + 1
                })
                .unwrap_or(1);
            next.max(bundled_next)
                .try_into()
                .map_err(|_| StoreError::Domain("动作族成员数量过多，请拆分为新的动作族。"))?
        }
    };

    let mut asset_values = Vec::new();
    let mut assets = Vec::new();
    if input.images.is_empty() {
        let previous = previous
            .as_ref()
            .ok_or(StoreError::Domain("请为动作上传 1 至 4 张 PNG 示意图。"))?;
        verify_pin_images(&tx, &previous.pin, ExerciseOrigin::Custom)?;
        for asset in &previous.pin.assets {
            asset_values.push(json!({
                "path": asset.path,
                "caption": asset.caption,
                "status": "available",
                "required": asset.required,
                "sha256": asset.sha256,
            }));
        }
        assets = previous.pin.assets.clone();
    } else {
        for image in &input.images {
            if !image.png_bytes.is_empty() {
                let verified = decode_png(&image.png_bytes)?;
                let path = format!("images/custom/{}.png", verified.sha256);
                tx.execute(
                    "INSERT OR IGNORE INTO library_asset (sha256, bytes, thumbnail, width, height, created_at) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        verified.sha256,
                        image.png_bytes,
                        verified.thumbnail,
                        verified.width,
                        verified.height,
                        timestamp,
                    ],
                )?;
                asset_values.push(json!({
                    "path": path,
                    "caption": image.caption,
                    "status": "available",
                    "required": image.required,
                    "sha256": verified.sha256,
                }));
                assets.push(AssetPin {
                    path,
                    sha256: verified.sha256,
                    caption: image.caption.clone(),
                    required: image.required,
                    availability: AssetAvailability::Available,
                });
            } else if let Some(existing_hash) = &image.existing_asset_sha256 {
                let linked: bool = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM library_version_asset va \
                     JOIN library_version v ON v.content_sha256 = va.content_sha256 \
                     WHERE va.asset_sha256 = ?1 AND v.exercise_key = ?2)",
                    params![existing_hash, exercise_key],
                    |row| row.get(0),
                )?;
                if !linked {
                    return Err(StoreError::Domain("只能复用当前自定义动作已有的示意图。"));
                }
                let existing = previous
                    .as_ref()
                    .and_then(|record| {
                        record
                            .pin
                            .assets
                            .iter()
                            .find(|a| &a.sha256 == existing_hash)
                    })
                    .ok_or(StoreError::Domain("找不到要保留的已有示意图，请重新选择。"))?;
                let asset = AssetPin {
                    path: existing.path.clone(),
                    sha256: existing.sha256.clone(),
                    caption: image.caption.clone(),
                    required: image.required,
                    availability: AssetAvailability::Available,
                };
                verify_custom_asset(&tx, &asset)?;
                asset_values.push(json!({
                    "path": asset.path,
                    "caption": asset.caption,
                    "status": "available",
                    "required": asset.required,
                    "sha256": asset.sha256,
                }));
                assets.push(asset);
            } else {
                return Err(StoreError::Domain("请上传 PNG 示意图或选择已有图片。"));
            }
        }
    }

    let classification = json!({
        "family_key": family_key,
        "variant_role": input.variant_role,
        "variant_order": variant_order,
        "parent_exercise_key": input.parent_exercise_ref.as_ref().map(|r| &r.key),
        "starting_position_class": input.starting_position_class,
    });
    let mut canonical = json!({
        "exercise": {"source": "custom", "key": exercise_key},
        "canonical_name": input.name,
        "aliases": aliases,
        "category": input.category.as_str(),
        "secondary_body_areas": input.secondary_areas,
        "counting": input.counting,
        "classification": classification,
        "guidance": input.guidance,
        "primary_body_areas": input.primary_areas,
        "images": asset_values,
    });
    sort_json(&mut canonical);
    let content_sha256 = sha256_hex(&serde_json::to_vec(&canonical)?);
    let content_id = format!("training-feedback.{exercise_key}.zh-CN");

    if load_version(&tx, &content_sha256)?.is_some() {
        tx.commit()?;
        return detail(store, &content_sha256);
    }

    let exercise_ref = ExerciseRef {
        source: ExerciseSource::Custom,
        key: exercise_key.clone(),
    };
    let pin = ExercisePin {
        exercise_ref: exercise_ref.clone(),
        name: input.name.clone(),
        content: crate::prescription::ContentPin {
            id: content_id,
            version,
            sha256: content_sha256.clone(),
        },
        body_areas: input.primary_areas.clone(),
        classification: crate::prescription::ClassificationPin {
            family_key: family_key.clone(),
            variant_role: input.variant_role,
            variant_order,
            parent_exercise: input.parent_exercise_ref.clone(),
            starting_position_class: input.starting_position_class,
        },
        guidance: input.guidance.clone(),
        assets: assets.clone(),
        enabled: false,
        reviewed: false,
        counting: input.counting.clone(),
        supporting: input.category != ExerciseCategory::Main,
    };

    tx.execute(
        "INSERT INTO library_version \
         (content_sha256, exercise_key, origin, content_id, version, category, aliases_json, secondary_areas_json, pin_json, enabled, reviewed, removed_at, created_at) \
         VALUES (?1, ?2, 'custom', ?3, ?4, ?5, ?6, ?7, ?8, 0, 0, NULL, ?9)",
        params![
            content_sha256,
            exercise_key,
            pin.content.id,
            version,
            input.category.as_str(),
            serde_json::to_string(&aliases)?,
            serde_json::to_string(&input.secondary_areas)?,
            serde_json::to_string(&pin)?,
            timestamp,
        ],
    )?;
    for asset in &assets {
        tx.execute(
            "INSERT OR IGNORE INTO library_version_asset (content_sha256, asset_sha256, path) VALUES (?1, ?2, ?3)",
            params![content_sha256, asset.sha256, asset.path],
        )?;
    }
    let action = if version == 1 {
        "custom_created"
    } else {
        "version_created"
    };
    insert_audit(
        &tx,
        now,
        action,
        Some(&exercise_key),
        Some(&content_sha256),
        None,
        None,
        &format!(
            "{}「{}」（v{version}）",
            if version == 1 {
                "新建自定义动作"
            } else {
                "保存自定义动作新版本"
            },
            pin.name
        ),
        &json!({"version": version, "eligible": pin.text_complete() && pin.images_valid()}),
    )?;
    tx.commit()?;
    detail(store, &content_sha256)
}

pub fn set_exercise_enabled(
    store: &Store,
    reference: &str,
    enabled: bool,
    now: DateTime<Utc>,
) -> StoreResult<Detail> {
    let tx = store.begin_immediate()?;
    let record = load_version(&tx, reference)?
        .ok_or(StoreError::NotFound("找不到指定的动作版本，请重新选择。"))?;
    if record.removed_at.is_some() {
        return Err(StoreError::Domain(
            "该动作版本已移除，请先申请恢复后再启用。",
        ));
    }
    let timestamp = format_ts(now);
    if enabled {
        if !record.pin.text_complete() {
            return Err(StoreError::Domain("指导文字尚未完整，补全后才能启用。"));
        }
        verify_pin_images(&tx, &record.pin, record.origin)?;
        ensure_version_row(&tx, &record, &timestamp)?;
        tx.execute(
            "UPDATE library_version SET enabled = 0 WHERE exercise_key = ?1 AND enabled = 1",
            [&record.exercise_key],
        )?;
        tx.execute(
            "UPDATE library_version SET enabled = 1 WHERE content_sha256 = ?1",
            [reference],
        )?;
    } else {
        ensure_version_row(&tx, &record, &timestamp)?;
        tx.execute(
            "UPDATE library_version SET enabled = 0 WHERE content_sha256 = ?1",
            [reference],
        )?;
    }
    insert_audit(
        &tx,
        now,
        if enabled {
            "exercise_enabled"
        } else {
            "exercise_disabled"
        },
        Some(&record.exercise_key),
        Some(reference),
        None,
        None,
        &format!(
            "{}动作「{}」（v{}）",
            if enabled { "启用" } else { "停用" },
            record.pin.name,
            record.pin.content.version
        ),
        &json!({"enabled": enabled}),
    )?;
    tx.commit()?;
    detail(store, reference)
}

pub fn list_exercise_versions(store: &Store, reference: &str) -> StoreResult<ExerciseVersions> {
    let record = load_version(&store.conn, reference)?
        .ok_or(StoreError::NotFound("找不到指定的动作版本，请重新选择。"))?;
    let mut records: Vec<VersionRecord> = if record.origin == ExerciseOrigin::Bundled {
        bundled()
            .map(|catalog| {
                catalog
                    .entries
                    .iter()
                    .filter(|entry| entry.pin.exercise_ref.key == record.exercise_key)
                    .map(bundled_record)
                    .collect()
            })
            .unwrap_or_default()
    } else {
        let mut stmt = store.conn.prepare(&format!(
            "{VERSION_SELECT} WHERE exercise_key = ?1 ORDER BY version DESC"
        ))?;
        stmt.query_map([&record.exercise_key], read_version_row)?
            .collect::<Result<Vec<_>, _>>()?
    };
    // Merge any persisted bundled override (enabled/reviewed/removed) over the static entry.
    if record.origin == ExerciseOrigin::Bundled {
        if let Some(persisted) = records.first_mut() {
            if let Some(stored) = load_version(&store.conn, &persisted.content_sha256)? {
                *persisted = stored;
            }
        }
    }
    records.sort_by_key(|item| std::cmp::Reverse(item.pin.content.version));
    let refs: Vec<String> = records.iter().map(|r| r.content_sha256.clone()).collect();
    let mut counts = impact_counts_for(&store.conn, &refs)?;
    let items = records
        .iter()
        .map(|item| item.summary(counts.remove(&item.content_sha256).unwrap_or_default()))
        .collect();
    Ok(ExerciseVersions {
        exercise_key: record.exercise_key,
        items,
    })
}

pub fn add_exercise_alias(
    store: &Store,
    reference: &str,
    alias: &str,
    now: DateTime<Utc>,
) -> StoreResult<Detail> {
    let record = load_version(&store.conn, reference)?
        .ok_or(StoreError::NotFound("找不到指定的动作版本，请重新选择。"))?;
    let aliases = clean_aliases(vec![alias.to_owned()])?;
    let Some(alias) = aliases.into_iter().next() else {
        return Err(StoreError::Domain("别名不能为空。"));
    };
    if record
        .aliases
        .iter()
        .any(|a| a.eq_ignore_ascii_case(&alias))
    {
        return Err(StoreError::Domain("该别名已存在，无需重复添加。"));
    }
    let tx = store.begin_immediate()?;
    let existing: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM library_alias WHERE exercise_key = ?1 AND lower(alias) = lower(?2))",
        params![record.exercise_key, alias],
        |row| row.get(0),
    )?;
    if existing {
        return Err(StoreError::Domain("该别名已存在，无需重复添加。"));
    }
    tx.execute(
        "INSERT INTO library_alias (id, exercise_key, alias, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![
            Uuid::new_v4().to_string(),
            record.exercise_key,
            alias,
            format_ts(now)
        ],
    )?;
    insert_audit(
        &tx,
        now,
        "alias_added",
        Some(&record.exercise_key),
        Some(reference),
        None,
        None,
        &format!("为「{}」添加别名", record.pin.name),
        &json!({"alias": alias}),
    )?;
    tx.commit()?;
    detail(store, reference)
}

pub fn remove_exercise_alias(
    store: &Store,
    reference: &str,
    alias: &str,
    now: DateTime<Utc>,
) -> StoreResult<Detail> {
    let record = load_version(&store.conn, reference)?
        .ok_or(StoreError::NotFound("找不到指定的动作版本，请重新选择。"))?;
    let tx = store.begin_immediate()?;
    let removed = tx.execute(
        "DELETE FROM library_alias WHERE exercise_key = ?1 AND alias = ?2",
        params![record.exercise_key, alias.trim()],
    )?;
    if removed == 0 {
        return Err(StoreError::Domain(
            "未找到可移除的自定义别名；内置别名需通过新版本修改。",
        ));
    }
    insert_audit(
        &tx,
        now,
        "alias_removed",
        Some(&record.exercise_key),
        Some(reference),
        None,
        None,
        &format!("移除「{}」的自定义别名", record.pin.name),
        &json!({"alias": alias.trim()}),
    )?;
    tx.commit()?;
    detail(store, reference)
}

fn root_aliases(conn: &Connection, exercise_key: &str) -> StoreResult<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT alias FROM library_alias WHERE exercise_key = ?1 ORDER BY created_at, id",
    )?;
    let aliases = stmt
        .query_map([exercise_key], |row| row.get(0))?
        .collect::<Result<Vec<String>, _>>()?;
    Ok(aliases)
}

// ---------------------------------------------------------------------------
// Unified list, detail, facets and impact
// ---------------------------------------------------------------------------

struct ReferenceIndex {
    plans: HashMap<String, Vec<ImpactPlan>>,
    sessions: HashMap<String, BTreeSet<String>>,
    variants: HashMap<String, Vec<ImpactVariant>>,
    reviews: HashMap<String, usize>,
    exports: u64,
}

impl ReferenceIndex {
    fn counts_for(&self, references: &[String]) -> HashMap<String, ImpactCounts> {
        let mut result: HashMap<String, ImpactCounts> = references
            .iter()
            .map(|r| (r.clone(), ImpactCounts::default()))
            .collect();
        for reference in references {
            let counts = result.get_mut(reference).expect("reference indexed");
            counts.plans = self.plans.get(reference).map(Vec::len).unwrap_or(0);
            counts.sessions = self.sessions.get(reference).map(BTreeSet::len).unwrap_or(0);
            counts.reviews = self.reviews.get(reference).copied().unwrap_or(0);
            counts.variants = self.variants.get(reference).map(Vec::len).unwrap_or(0);
        }
        result
    }

    fn full_impact(&self, references: &[String], conn: &Connection) -> StoreResult<RemovalImpact> {
        let mut plans: Vec<ImpactPlan> = references
            .iter()
            .flat_map(|reference| self.plans.get(reference).cloned().unwrap_or_default())
            .collect();
        plans.sort_by(|a, b| a.revision_id.cmp(&b.revision_id));
        plans.dedup_by(|a, b| a.revision_id == b.revision_id);

        let mut session_ids = BTreeSet::new();
        for reference in references {
            if let Some(ids) = self.sessions.get(reference) {
                session_ids.extend(ids.iter().cloned());
            }
        }
        let mut sessions = Vec::new();
        for session_id in session_ids {
            let session = conn.query_row(
                "SELECT plan_name, training_date, status FROM training_session WHERE id = ?1",
                [&session_id],
                |row| {
                    Ok(ImpactSession {
                        session_id: session_id.clone(),
                        plan_name: row.get(0)?,
                        training_date: row.get(1)?,
                        status: row.get(2)?,
                    })
                },
            )?;
            sessions.push(session);
        }

        let mut reviews = Vec::new();
        for reference in references {
            let mut stmt = conn.prepare(
                "SELECT id, conclusion, reviewer FROM library_review WHERE content_sha256 = ?1 AND status != 'revoked' ORDER BY id",
            )?;
            let items = stmt
                .query_map([reference], |row| {
                    Ok(ImpactReview {
                        review_id: row.get(0)?,
                        conclusion: row.get(1)?,
                        reviewer: row.get(2)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            reviews.extend(items);
        }
        reviews.sort_by(|a, b| a.review_id.cmp(&b.review_id));
        reviews.dedup_by(|a, b| a.review_id == b.review_id);

        let mut variants: Vec<ImpactVariant> = references
            .iter()
            .flat_map(|reference| self.variants.get(reference).cloned().unwrap_or_default())
            .collect();
        variants.sort_by(|a, b| a.exercise_ref.cmp(&b.exercise_ref));
        variants.dedup_by(|a, b| a.exercise_ref == b.exercise_ref);

        let hash = canonical_hash(&(&plans, &sessions, &reviews, &variants, self.exports))?;
        Ok(RemovalImpact {
            plans,
            sessions,
            reviews,
            variants,
            exports: self.exports,
            hash,
        })
    }
}

fn build_reference_index(
    conn: &Connection,
    all_records: &[VersionRecord],
) -> StoreResult<ReferenceIndex> {
    let targets: HashSet<&str> = all_records
        .iter()
        .map(|record| record.content_sha256.as_str())
        .collect();
    let mut plans: HashMap<String, Vec<ImpactPlan>> = HashMap::new();
    if table_exists(conn, "training_plan_revision")? {
        let mut stmt = conn.prepare(
            "SELECT r.id, r.plan_id, r.revision_number, r.status, r.name, t.value, count(*) \
             FROM training_plan_revision r LEFT JOIN plan_draft d ON d.revision_id = r.id, \
             json_tree(CASE WHEN r.status='draft' THEN d.document_json ELSE r.prescription_json END) t \
             WHERE r.status IN ('draft', 'active') AND t.type='text' AND t.key IN ('exerciseRef','sha256') \
             GROUP BY r.id, t.value",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(5)?,
                ImpactPlan {
                    revision_id: row.get(0)?,
                    plan_id: row.get(1)?,
                    revision_number: row.get(2)?,
                    status: row.get(3)?,
                    name: row.get(4)?,
                    occurrences: row.get(6)?,
                },
            ))
        })?;
        for row in rows {
            let (hash, plan) = row?;
            if targets.contains(hash.as_str()) {
                plans.entry(hash).or_default().push(plan);
            }
        }
    }

    let mut sessions: HashMap<String, BTreeSet<String>> = HashMap::new();
    if table_exists(conn, "training_occurrence")? {
        let mut stmt = conn.prepare(
            "SELECT DISTINCT o.session_id, t.value FROM training_occurrence o, json_tree(o.snapshot_json) t \
             WHERE t.key = 'sha256'",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        for row in rows {
            let (session_id, hash) = row?;
            if targets.contains(hash.as_str()) {
                sessions.entry(hash).or_default().insert(session_id);
            }
        }
    }

    let mut variants: HashMap<String, Vec<ImpactVariant>> = HashMap::new();
    for record in all_records {
        if let Some(parent) = &record.pin.classification.parent_exercise {
            let parent_hash = all_records
                .iter()
                .find(|candidate| {
                    candidate.exercise_key == parent.key && candidate.removed_at.is_none()
                })
                .map(|candidate| candidate.content_sha256.clone());
            if let Some(parent_hash) = parent_hash {
                variants
                    .entry(parent_hash)
                    .or_default()
                    .push(ImpactVariant {
                        exercise_ref: record.content_sha256.clone(),
                        name: record.pin.name.clone(),
                        origin: record.origin,
                        enabled: record.enabled && record.removed_at.is_none(),
                        removed: record.removed_at.is_some(),
                    });
            }
        }
    }

    let mut reviews: HashMap<String, usize> = HashMap::new();
    let mut stmt = conn.prepare(
        "SELECT content_sha256, count(*) FROM library_review WHERE status != 'revoked' GROUP BY content_sha256",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, usize>(1)?))
    })?;
    for row in rows {
        let (hash, count) = row?;
        if targets.contains(hash.as_str()) {
            reviews.insert(hash, count);
        }
    }
    let exports: u64 = conn.query_row("SELECT count(*) FROM library_audit_export", [], |row| {
        row.get(0)
    })?;
    Ok(ReferenceIndex {
        plans,
        sessions,
        variants,
        reviews,
        exports,
    })
}

fn impact_counts_for(
    conn: &Connection,
    references: &[String],
) -> StoreResult<HashMap<String, ImpactCounts>> {
    if references.is_empty() {
        return Ok(HashMap::new());
    }
    let all_records = load_all_records(conn, true)?;
    Ok(build_reference_index(conn, &all_records)?.counts_for(references))
}

fn load_all_records(conn: &Connection, include_removed: bool) -> StoreResult<Vec<VersionRecord>> {
    let mut stmt = conn.prepare(&format!(
        "{VERSION_SELECT} ORDER BY origin, exercise_key, version DESC"
    ))?;
    let persisted = stmt
        .query_map([], read_version_row)?
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen_bundled = HashSet::new();
    let mut records = Vec::new();
    for record in persisted {
        if record.origin == ExerciseOrigin::Bundled {
            seen_bundled.insert(record.content_sha256.clone());
        }
        if !include_removed && record.removed_at.is_some() {
            continue;
        }
        records.push(record);
    }
    if let Some(catalog) = bundled() {
        for entry in &catalog.entries {
            if !seen_bundled.contains(&entry.pin.content.sha256) {
                records.push(bundled_record(entry));
            }
        }
    }
    Ok(records)
}

pub fn list_exercises(store: &Store, search: &Search) -> StoreResult<Page> {
    if !(1..=50).contains(&search.limit) {
        return Err(StoreError::Domain("每页请读取 1 至 50 个动作。"));
    }
    let query = search.query.trim().to_lowercase();
    let area = search
        .area
        .as_deref()
        .map(str::trim)
        .filter(|a| !a.is_empty());
    let position = search
        .position
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty());
    if let Some(position) = position {
        if position_from_key(position).is_none() {
            return Err(StoreError::Domain("体位筛选条件无效，请重新选择。"));
        }
    }

    let mut records = load_all_records(&store.conn, true)?;
    if !query.is_empty() {
        let mut aliases = store
            .conn
            .prepare("SELECT exercise_key, alias FROM library_alias")?;
        let mut extra = HashMap::<String, Vec<String>>::new();
        for row in aliases.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })? {
            let (key, alias) = row?;
            extra.entry(key).or_default().push(alias);
        }
        for record in &mut records {
            if let Some(items) = extra.get(&record.exercise_key) {
                record.aliases.extend_from_slice(items);
            }
        }
    }
    records.retain(|record| {
        if search.origin.is_some_and(|origin| record.origin != origin) {
            return false;
        }
        if search
            .enabled
            .is_some_and(|enabled| record.enabled != enabled)
        {
            return false;
        }
        if search
            .reviewed
            .is_some_and(|reviewed| record.reviewed != reviewed)
        {
            return false;
        }
        if search
            .removed
            .is_some_and(|removed| (record.removed_at.is_some()) != removed)
        {
            return false;
        }
        if let Some(position) = position {
            if position_key(record.pin.classification.starting_position_class) != position {
                return false;
            }
        }
        if let Some(family) = search
            .family_key
            .as_deref()
            .map(str::trim)
            .filter(|f| !f.is_empty())
        {
            if record.pin.classification.family_key.as_deref() != Some(family) {
                return false;
            }
        }
        if let Some(area) = area {
            if !record.pin.body_areas.iter().any(|a| a == area)
                && !record.secondary_areas.iter().any(|a| a == area)
            {
                return false;
            }
        }
        if !query.is_empty() {
            let matches_name = record.pin.name.to_lowercase().contains(&query);
            let matches_alias = record
                .aliases
                .iter()
                .any(|a| a.to_lowercase().contains(&query));
            if !matches_name && !matches_alias {
                return false;
            }
        }
        true
    });

    // Deterministic order: bundled catalog order first, then custom by name and version.
    let catalog_order: HashMap<&str, usize> = bundled()
        .map(|catalog| {
            catalog
                .entries
                .iter()
                .enumerate()
                .map(|(index, entry)| (entry.pin.content.sha256.as_str(), index))
                .collect()
        })
        .unwrap_or_default();
    records.sort_by(|a, b| {
        let rank = |r: &VersionRecord| match r.origin {
            ExerciseOrigin::Bundled => (
                0,
                catalog_order
                    .get(r.content_sha256.as_str())
                    .copied()
                    .unwrap_or(usize::MAX),
                String::new(),
            ),
            ExerciseOrigin::Custom => (1, 0, r.pin.name.clone()),
        };
        rank(a)
            .cmp(&rank(b))
            .then_with(|| b.pin.content.version.cmp(&a.pin.content.version))
    });

    let mut hasher = DefaultHasher::new();
    search.root_token.hash(&mut hasher);
    for record in &records {
        record.content_sha256.hash(&mut hasher);
    }
    (
        root_scope(&store.conn)?,
        &query,
        area,
        position,
        &search.family_key,
        search.origin.map(ExerciseOrigin::as_str),
        search.enabled,
        search.reviewed,
        search.removed,
    )
        .hash(&mut hasher);
    let scope = format!("{:x}", hasher.finish());
    let start = match &search.cursor {
        None => 0,
        Some(cursor) => cursor
            .strip_prefix(&format!("{scope}:"))
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|index| *index <= records.len())
            .ok_or(StoreError::StaleTarget)?,
    };
    let end = (start + search.limit).min(records.len());
    let page_records = &records[start..end];
    let refs: Vec<String> = page_records
        .iter()
        .map(|r| r.content_sha256.clone())
        .collect();
    let mut counts = impact_counts_for(&store.conn, &refs)?;
    let items = page_records
        .iter()
        .map(|record| record.card(counts.remove(&record.content_sha256).unwrap_or_default()))
        .collect();
    let next_cursor = (end < records.len()).then(|| format!("{scope}:{end}"));
    Ok(Page { items, next_cursor })
}

pub fn detail(store: &Store, reference: &str) -> StoreResult<Detail> {
    let record = load_version(&store.conn, reference)?
        .ok_or(StoreError::NotFound("找不到指定的动作版本，请重新选择。"))?;
    let extra_aliases = root_aliases(&store.conn, &record.exercise_key)?;
    let mut aliases = record.aliases.clone();
    for alias in extra_aliases {
        if !aliases
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(&alias))
        {
            aliases.push(alias);
        }
    }
    let refs = vec![record.content_sha256.clone()];
    let all_records = load_all_records(&store.conn, true)?;
    let impact =
        build_reference_index(&store.conn, &all_records)?.full_impact(&refs, &store.conn)?;
    let counts = impact.counts();
    let assets = record
        .pin
        .assets
        .iter()
        .map(|asset| AssetSummary {
            path: asset.path.clone(),
            sha256: asset.sha256.clone(),
            caption: asset.caption.clone(),
            required: asset.required,
            available: asset.is_usable()
                && match record.origin {
                    ExerciseOrigin::Bundled => bundled()
                        .and_then(|c| c.image(&asset.sha256, Size::Original).ok())
                        .is_some(),
                    ExerciseOrigin::Custom => verify_custom_asset(&store.conn, asset).is_ok(),
                },
        })
        .collect();
    Ok(Detail {
        card: record.card(counts),
        original: record.picture(Size::Original, false),
        caption: record
            .pin
            .assets
            .first()
            .map(|asset| asset.caption.clone())
            .unwrap_or_else(|| "动作示意图".to_owned()),
        aliases,
        counting: record.pin.counting.clone(),
        content_id: record.pin.content.id.clone(),
        created_at: record.created_at.clone(),
        assets,
        impact,
        guidance: record.pin.guidance.clone(),
    })
}

pub fn list_exercise_facets(store: &Store) -> StoreResult<ExerciseFacets> {
    let records = load_all_records(&store.conn, false)?;
    let mut areas: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut positions: BTreeMap<String, usize> = BTreeMap::new();
    let mut families: BTreeMap<String, usize> = BTreeMap::new();
    for record in &records {
        for area in &record.pin.body_areas {
            areas.entry(area.clone()).or_default().1 += 1;
        }
        for area in record.pin.body_areas.iter().chain(&record.secondary_areas) {
            areas.entry(area.clone()).or_default().0 += 1;
        }
        *positions
            .entry(position_key(record.pin.classification.starting_position_class).to_owned())
            .or_default() += 1;
        if let Some(family) = &record.pin.classification.family_key {
            *families.entry(family.clone()).or_default() += 1;
        }
    }
    let mut family_names: HashMap<String, String> = bundled()
        .map(|catalog| {
            catalog
                .families
                .iter()
                .map(|f| (f.key.clone(), f.name.clone()))
                .collect()
        })
        .unwrap_or_default();
    let mut stmt = store.conn.prepare("SELECT key, name FROM library_family")?;
    for row in stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })? {
        let (key, name) = row?;
        family_names.entry(key).or_insert(name);
    }
    Ok(ExerciseFacets {
        areas: areas
            .into_iter()
            .map(|(name, (count, primary_count))| AreaFacet {
                name,
                count,
                primary_count,
            })
            .collect(),
        positions: positions
            .into_iter()
            .map(|(key, count)| PositionFacet {
                label: position_from_key(&key)
                    .map(position_label)
                    .unwrap_or("体位未注明")
                    .to_owned(),
                key,
                count,
            })
            .collect(),
        families: families
            .into_iter()
            .map(|(key, count)| FamilyFacet {
                name: family_names
                    .get(&key)
                    .cloned()
                    .unwrap_or_else(|| key.clone()),
                key,
                count,
            })
            .collect(),
    })
}

// ---------------------------------------------------------------------------
// Audit trail
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn insert_audit(
    conn: &Connection,
    now: DateTime<Utc>,
    action: &str,
    exercise_key: Option<&str>,
    exercise_ref: Option<&str>,
    request_id: Option<&str>,
    review_id: Option<&str>,
    summary: &str,
    details: &Value,
) -> StoreResult<()> {
    conn.execute(
        "INSERT INTO library_audit_event \
         (id, occurred_at, action, exercise_key, exercise_ref, request_id, review_id, summary, details_json) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            Uuid::new_v4().to_string(),
            format_ts(now),
            action,
            exercise_key,
            exercise_ref,
            request_id,
            review_id,
            summary,
            serde_json::to_string(details)?,
        ],
    )?;
    Ok(())
}

pub fn list_library_audit(
    store: &Store,
    exercise_ref: Option<&str>,
    action: Option<&str>,
    cursor: Option<&str>,
    limit: usize,
) -> StoreResult<LibraryAuditPage> {
    if !(1..=100).contains(&limit) {
        return Err(StoreError::Domain("每页请读取 1 至 100 条审计记录。"));
    }
    let exercise_ref = exercise_ref.map(str::trim).filter(|s| !s.is_empty());
    let action = action.map(str::trim).filter(|s| !s.is_empty());
    let mut hasher = DefaultHasher::new();
    (root_scope(&store.conn)?, exercise_ref, action).hash(&mut hasher);
    let scope = format!("{:x}", hasher.finish());
    let offset = match cursor {
        None => 0,
        Some(cursor) => cursor
            .strip_prefix(&format!("{scope}:"))
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or(StoreError::StaleTarget)?,
    };
    let total: usize = store.conn.query_row(
        "SELECT count(*) FROM library_audit_event WHERE (?1 IS NULL OR exercise_ref = ?1) AND (?2 IS NULL OR action = ?2)",
        params![exercise_ref, action],
        |row| row.get(0),
    )?;
    let mut stmt = store.conn.prepare(
        "SELECT id, occurred_at, action, exercise_key, exercise_ref, request_id, review_id, summary, details_json \
         FROM library_audit_event WHERE (?1 IS NULL OR exercise_ref = ?1) AND (?2 IS NULL OR action = ?2) \
         ORDER BY occurred_at DESC, id DESC LIMIT ?3 OFFSET ?4",
    )?;
    let items = stmt
        .query_map(
            params![exercise_ref, action, limit as i64, offset as i64],
            |row| {
                Ok(LibraryAuditEntry {
                    id: row.get(0)?,
                    occurred_at: row.get(1)?,
                    action: row.get(2)?,
                    exercise_key: row.get(3)?,
                    exercise_ref: row.get(4)?,
                    request_id: row.get(5)?,
                    review_id: row.get(6)?,
                    summary: row.get(7)?,
                    details_json: row.get(8)?,
                })
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    let next_offset = offset + items.len();
    let next_cursor = (next_offset < total).then(|| format!("{scope}:{next_offset}"));
    Ok(LibraryAuditPage { items, next_cursor })
}

fn csv_cell(value: &str) -> String {
    let safe = match value.as_bytes().first() {
        Some(b'=' | b'+' | b'-' | b'@') => format!("'{value}"),
        None => String::new(),
        _ => value.to_owned(),
    };
    format!("\"{}\"", safe.replace('"', "\"\""))
}

fn markdown_cell(value: &str) -> String {
    value.replace('|', "\\|").replace(['\r', '\n'], " ")
}

pub fn export_library_audit(
    store: &Store,
    format: AuditExportFormat,
    now: DateTime<Utc>,
) -> StoreResult<LibraryAuditExport> {
    let audit_events = {
        let mut stmt = store.conn.prepare(
            "SELECT occurred_at, action, exercise_ref, request_id, review_id, summary, details_json \
             FROM library_audit_event ORDER BY occurred_at DESC, id DESC",
        )?;
        stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?
    };
    let name_by_ref: HashMap<String, String> = load_all_records(&store.conn, true)?
        .into_iter()
        .map(|record| (record.content_sha256, record.pin.name))
        .collect();

    let audit_table = AuditTable {
        name: "audit_events".to_owned(),
        title: "审计事件".to_owned(),
        columns: [
            "时间",
            "操作",
            "动作名称",
            "版本指纹",
            "申请编号",
            "审核编号",
            "摘要",
            "详情",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
        rows: audit_events
            .iter()
            .map(
                |(time, action, reference, request_id, review_id, summary, details)| {
                    vec![
                        time.clone(),
                        action.clone(),
                        reference
                            .as_ref()
                            .and_then(|r| name_by_ref.get(r))
                            .cloned()
                            .unwrap_or_default(),
                        reference.clone().unwrap_or_default(),
                        request_id.clone().unwrap_or_default(),
                        review_id.clone().unwrap_or_default(),
                        summary.clone(),
                        details.clone(),
                    ]
                },
            )
            .collect(),
    };

    let review_table = {
        let mut stmt = store.conn.prepare(
            "SELECT r.id, r.content_sha256, r.conclusion, r.status, r.reviewer, r.occurred_at, \
             r.confirmed_at, r.revoked_at, a.file_name, r.attachment_sha256 \
             FROM library_review r LEFT JOIN library_review_attachment a ON a.sha256 = r.attachment_sha256 \
             ORDER BY r.created_at DESC, r.id DESC",
        )?;
        let rows = stmt
            .query_map([], |row| {
                let reference = row.get::<_, String>(1)?;
                let name = name_by_ref.get(&reference).cloned().unwrap_or_default();
                Ok(vec![
                    row.get::<_, String>(0)?,
                    name,
                    reference,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<String>>(5)?.unwrap_or_default(),
                    row.get::<_, String>(6)?,
                    row.get::<_, Option<String>>(7)?.unwrap_or_default(),
                    row.get::<_, Option<String>>(8)?.unwrap_or_default(),
                    row.get::<_, Option<String>>(9)?.unwrap_or_default(),
                ])
            })?
            .collect::<Result<Vec<_>, _>>()?;
        AuditTable {
            name: "review_records".to_owned(),
            title: "外部审核记录".to_owned(),
            columns: [
                "审核编号",
                "动作名称",
                "版本指纹",
                "结论",
                "状态",
                "审核来源",
                "发生时间",
                "确认时间",
                "撤销时间",
                "原件文件名",
                "原件指纹",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
            rows,
        }
    };

    let request_table = {
        let mut stmt = store.conn.prepare(
            "SELECT r.id, r.action, r.status, r.requested_at, r.reason, r.impact_hash, t.content_sha256, \
             (SELECT group_concat(kind || ':' || occurred_at || ' ' || note, char(10)) FROM library_request_event e WHERE e.request_id = r.id ORDER BY e.occurred_at, e.id) \
             FROM library_request r JOIN library_request_target t ON t.request_id = r.id \
             ORDER BY r.requested_at DESC, r.id DESC",
        )?;
        let rows = stmt
            .query_map([], |row| {
                Ok(vec![
                    row.get::<_, String>(0)?,
                    if row.get::<_, String>(1)? == "removal" {
                        "移除"
                    } else {
                        "恢复"
                    }
                    .to_owned(),
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<String>>(7)?.unwrap_or_default(),
                    row.get::<_, String>(5)?,
                ])
            })?
            .collect::<Result<Vec<_>, _>>()?;
        AuditTable {
            name: "governance_requests".to_owned(),
            title: "移除与恢复申请".to_owned(),
            columns: [
                "申请编号",
                "类型",
                "状态",
                "目标版本指纹",
                "申请时间",
                "申请理由",
                "处理轨迹",
                "影响指纹",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
            rows,
        }
    };

    let tables = vec![audit_table, review_table, request_table];
    let date = now.format("%Y%m%d").to_string();
    let (file_name, mime_type, text) = match format {
        AuditExportFormat::Json => (
            format!("training-feedback-library-audit-{date}.json"),
            "application/json",
            serde_json::to_string_pretty(&json!({
                "exportedAt": format_ts(now),
                "tables": tables,
            }))?,
        ),
        AuditExportFormat::Csv => {
            let table = &tables[0];
            let mut out = String::from("\u{feff}");
            out.push_str(
                &table
                    .columns
                    .iter()
                    .map(|c| csv_cell(c))
                    .collect::<Vec<_>>()
                    .join(","),
            );
            out.push_str("\r\n");
            for row in &table.rows {
                out.push_str(
                    &row.iter()
                        .map(|c| csv_cell(c))
                        .collect::<Vec<_>>()
                        .join(","),
                );
                out.push_str("\r\n");
            }
            (
                format!("training-feedback-library-audit-{date}.csv"),
                "text/csv;charset=utf-8",
                out,
            )
        }
        AuditExportFormat::Markdown => {
            let mut out = String::from("# 动作库审计导出\n\n");
            for table in &tables {
                out.push_str(&format!("## {}\n\n", table.title));
                out.push_str(&format!(
                    "| {} |\n",
                    table
                        .columns
                        .iter()
                        .map(|c| markdown_cell(c))
                        .collect::<Vec<_>>()
                        .join(" | ")
                ));
                out.push_str(&format!(
                    "| {} |\n",
                    table
                        .columns
                        .iter()
                        .map(|_| "---")
                        .collect::<Vec<_>>()
                        .join(" | ")
                ));
                for row in &table.rows {
                    out.push_str(&format!(
                        "| {} |\n",
                        row.iter()
                            .map(|c| markdown_cell(c))
                            .collect::<Vec<_>>()
                            .join(" | ")
                    ));
                }
                out.push('\n');
            }
            (
                format!("training-feedback-library-audit-{date}.md"),
                "text/markdown;charset=utf-8",
                out,
            )
        }
    };
    store.conn.execute(
        "INSERT INTO library_audit_export (id, exported_at, format, event_count, file_sha256) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            Uuid::new_v4().to_string(),
            format_ts(now),
            match format { AuditExportFormat::Json => "json", AuditExportFormat::Csv => "csv", AuditExportFormat::Markdown => "markdown" },
            tables[0].rows.len() as i64,
            sha256_hex(text.as_bytes()),
        ],
    )?;
    Ok(LibraryAuditExport {
        format,
        file_name,
        mime_type: mime_type.to_owned(),
        text,
        tables,
    })
}

// ---------------------------------------------------------------------------
// Removal / restore impact workflow
// ---------------------------------------------------------------------------

fn collect_targets(conn: &Connection, references: &[String]) -> StoreResult<Vec<VersionRecord>> {
    if references.is_empty() {
        return Err(StoreError::Domain("请至少选择一个动作版本。"));
    }
    if references.len() > 50 {
        return Err(StoreError::Domain("单次批量操作最多选择 50 个动作版本。"));
    }
    let mut seen = HashSet::new();
    let mut targets = Vec::new();
    for reference in references {
        if !seen.insert(reference) {
            continue;
        }
        let record = load_version(conn, reference)?.ok_or(StoreError::NotFound(
            "找不到指定的动作版本，请刷新后重新选择。",
        ))?;
        targets.push(record);
    }
    Ok(targets)
}

fn preview_action(
    conn: &Connection,
    action: LibraryActionKind,
    targets: &[VersionRecord],
) -> StoreResult<RemovalPreview> {
    let all = load_all_records(conn, true)?;
    let index = build_reference_index(conn, &all)?;
    let refs: Vec<String> = targets.iter().map(|t| t.content_sha256.clone()).collect();
    let impact = index.full_impact(&refs, conn)?;
    let counts = index.counts_for(&refs);
    let mut issues = Vec::new();
    for target in targets {
        match action {
            LibraryActionKind::Removal => {
                if target.removed_at.is_some() {
                    issues.push(format!(
                        "动作「{}」（v{}）已处于移除状态。",
                        target.pin.name, target.pin.content.version
                    ));
                }
            }
            LibraryActionKind::Restore => {
                if target.removed_at.is_none() {
                    issues.push(format!(
                        "动作「{}」（v{}）未被移除，无需恢复。",
                        target.pin.name, target.pin.content.version
                    ));
                } else if !target.pin.text_complete() {
                    issues.push(format!(
                        "动作「{}」（v{}）指导文字不完整，请先修订后再恢复。",
                        target.pin.name, target.pin.content.version
                    ));
                } else if let Err(error) = verify_pin_images(conn, &target.pin, target.origin) {
                    issues.push(format!(
                        "动作「{}」（v{}）：{}",
                        target.pin.name,
                        target.pin.content.version,
                        error.message()
                    ));
                }
            }
        }
    }
    let summaries = targets
        .iter()
        .map(|target| {
            target.summary(
                counts
                    .get(&target.content_sha256)
                    .copied()
                    .unwrap_or_default(),
            )
        })
        .collect();
    let can_request = issues.is_empty();
    Ok(RemovalPreview {
        action,
        targets: summaries,
        impact,
        issues,
        can_request,
    })
}

pub fn preview_exercise_action(
    store: &Store,
    action: LibraryActionKind,
    references: &[String],
) -> StoreResult<RemovalPreview> {
    let targets = collect_targets(&store.conn, references)?;
    preview_action(&store.conn, action, &targets)
}

fn load_request_targets(conn: &Connection, request_id: &str) -> StoreResult<Vec<VersionRecord>> {
    let mut stmt = conn.prepare(
        "SELECT v.content_sha256, v.exercise_key, v.origin, v.category, v.aliases_json, v.secondary_areas_json, \
         v.pin_json, v.enabled, v.reviewed, v.removed_at, v.created_at \
         FROM library_request_target t JOIN library_version v ON v.content_sha256 = t.content_sha256 \
         WHERE t.request_id = ?1 ORDER BY v.exercise_key, v.version",
    )?;
    let records = stmt
        .query_map([request_id], read_version_row)?
        .collect::<Result<Vec<_>, _>>()?;
    if records.is_empty() {
        return Err(StoreError::StaleTarget);
    }
    Ok(records)
}

fn request_summary(
    conn: &Connection,
    id: &str,
    action: LibraryActionKind,
    status: LibraryRequestStatus,
    reason: String,
    occurred_at: Option<String>,
    requested_at: String,
    applied_at: Option<String>,
    impact: RemovalImpact,
) -> StoreResult<LibraryRequestSummary> {
    let targets = load_request_targets(conn, id)?
        .into_iter()
        .map(|record| RequestTargetSummary {
            exercise_ref: record.content_sha256,
            name: record.pin.name,
            version: record.pin.content.version,
        })
        .collect();
    Ok(LibraryRequestSummary {
        id: id.to_owned(),
        action,
        status,
        reason,
        occurred_at,
        requested_at,
        applied_at,
        targets,
        impact,
    })
}

fn load_request_detail(conn: &Connection, request_id: &str) -> StoreResult<LibraryRequestDetail> {
    let (action, status, reason, occurred_at, requested_at, applied_at, impact_json) = conn
        .query_row(
            "SELECT action, status, reason, occurred_at, requested_at, applied_at, impact_json FROM library_request WHERE id = ?1",
            [request_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, String>(6)?,
                ))
            },
        )
        .optional()?
        .ok_or(StoreError::NotFound("找不到指定的管理申请，请刷新列表。"))?;
    let stored_impact: RemovalImpact = serde_json::from_str(&impact_json)?;
    let targets = load_request_targets(conn, request_id)?;
    let current_impact =
        preview_action(conn, LibraryActionKind::from_db(&action)?, &targets)?.impact;
    let impact_changed = current_impact.hash != stored_impact.hash;
    let mut stmt = conn.prepare(
        "SELECT kind, occurred_at, note, impact_hash FROM library_request_event WHERE request_id = ?1 ORDER BY occurred_at, id",
    )?;
    let events = stmt
        .query_map([request_id], |row| {
            Ok(LibraryRequestEvent {
                kind: LibraryRequestStatus::from_db(&row.get::<_, String>(0)?)?,
                occurred_at: row.get(1)?,
                note: row.get(2)?,
                impact_hash: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let summary = request_summary(
        conn,
        request_id,
        LibraryActionKind::from_db(&action)?,
        LibraryRequestStatus::from_db(&status)?,
        reason,
        occurred_at,
        requested_at,
        applied_at,
        stored_impact,
    )?;
    Ok(LibraryRequestDetail {
        summary,
        events,
        current_impact,
        impact_changed,
    })
}

pub fn get_library_request(store: &Store, request_id: &str) -> StoreResult<LibraryRequestDetail> {
    load_request_detail(&store.conn, request_id)
}

pub fn list_library_requests(
    store: &Store,
    status: Option<LibraryRequestStatus>,
    cursor: Option<&str>,
    limit: usize,
) -> StoreResult<LibraryRequestPage> {
    if !(1..=100).contains(&limit) {
        return Err(StoreError::Domain("每页请读取 1 至 100 条申请记录。"));
    }
    let mut hasher = DefaultHasher::new();
    (
        root_scope(&store.conn)?,
        status.map(LibraryRequestStatus::as_str),
    )
        .hash(&mut hasher);
    let scope = format!("{:x}", hasher.finish());
    let offset = match cursor {
        None => 0,
        Some(cursor) => cursor
            .strip_prefix(&format!("{scope}:"))
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or(StoreError::StaleTarget)?,
    };
    let total: usize = store.conn.query_row(
        "SELECT count(*) FROM library_request WHERE (?1 IS NULL OR status = ?1)",
        [status.map(LibraryRequestStatus::as_str)],
        |row| row.get(0),
    )?;
    let mut stmt = store.conn.prepare(
        "SELECT id, action, status, reason, occurred_at, requested_at, applied_at, impact_json \
         FROM library_request WHERE (?1 IS NULL OR status = ?1) ORDER BY requested_at DESC, id DESC LIMIT ?2 OFFSET ?3",
    )?;
    let mut items = Vec::new();
    let rows = stmt.query_map(
        params![
            status.map(LibraryRequestStatus::as_str),
            limit as i64,
            offset as i64
        ],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, String>(7)?,
            ))
        },
    )?;
    for row in rows {
        let (id, action, status, reason, occurred_at, requested_at, applied_at, impact_json) = row?;
        items.push(request_summary(
            &store.conn,
            &id,
            LibraryActionKind::from_db(&action)?,
            LibraryRequestStatus::from_db(&status)?,
            reason,
            occurred_at,
            requested_at,
            applied_at,
            serde_json::from_str(&impact_json)?,
        )?);
    }
    let next_offset = offset + items.len();
    let next_cursor = (next_offset < total).then(|| format!("{scope}:{next_offset}"));
    Ok(LibraryRequestPage { items, next_cursor })
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryRequestPage {
    pub items: Vec<LibraryRequestSummary>,
    pub next_cursor: Option<String>,
}

fn validate_event_date(value: Option<&str>) -> StoreResult<()> {
    if let Some(text) = value.filter(|text| !text.is_empty()) {
        if chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d").is_err()
            && DateTime::parse_from_rfc3339(text).is_err()
        {
            return Err(StoreError::Domain(
                "发生时间请填写日期或带时区的完整时间，也可以留空。",
            ));
        }
    }
    Ok(())
}

pub fn request_exercise_action(
    store: &Store,
    action: LibraryActionKind,
    references: &[String],
    reason: &str,
    occurred_at: Option<&str>,
    now: DateTime<Utc>,
) -> StoreResult<LibraryRequestDetail> {
    validate_event_date(occurred_at)?;
    if reason.trim().is_empty() {
        return Err(StoreError::Domain("请填写申请理由，便于后续追溯。"));
    }
    let tx = store.begin_immediate()?;
    let targets = collect_targets(&tx, references)?;
    let preview = preview_action(&tx, action, &targets)?;
    if !preview.can_request {
        return Err(StoreError::Domain(
            "部分目标当前状态不允许该操作，请查看影响预览后重试。",
        ));
    }
    let timestamp = format_ts(now);
    for target in &targets {
        ensure_version_row(&tx, target, &timestamp)?;
    }
    let request_id = Uuid::new_v4().to_string();
    tx.execute(
        "INSERT INTO library_request (id, action, status, reason, impact_json, impact_hash, occurred_at, requested_at) \
         VALUES (?1, ?2, 'requested', ?3, ?4, ?5, ?6, ?7)",
        params![
            request_id,
            action.as_str(),
            reason,
            serde_json::to_string(&preview.impact)?,
            preview.impact.hash,
            occurred_at.map(str::trim).filter(|s| !s.is_empty()),
            timestamp,
        ],
    )?;
    for target in &targets {
        tx.execute(
            "INSERT INTO library_request_target (request_id, content_sha256) VALUES (?1, ?2)",
            params![request_id, target.content_sha256],
        )?;
    }
    tx.execute(
        "INSERT INTO library_request_event (id, request_id, kind, occurred_at, note, impact_hash, impact_json) \
         VALUES (?1, ?2, 'requested', ?3, ?4, ?5, ?6)",
        params![
            Uuid::new_v4().to_string(),
            request_id,
            timestamp,
            reason,
            preview.impact.hash,
            serde_json::to_string(&preview.impact)?,
        ],
    )?;
    for target in &targets {
        insert_audit(
            &tx,
            now,
            match action {
                LibraryActionKind::Removal => "removal_requested",
                LibraryActionKind::Restore => "restore_requested",
            },
            Some(&target.exercise_key),
            Some(&target.content_sha256),
            Some(&request_id),
            None,
            &format!(
                "申请{}动作「{}」（v{}）",
                if action == LibraryActionKind::Removal {
                    "移除"
                } else {
                    "恢复"
                },
                target.pin.name,
                target.pin.content.version
            ),
            &json!({"reason": reason, "occurredAt": occurred_at, "impactHash": preview.impact.hash}),
        )?;
    }
    tx.commit()?;
    load_request_detail(&store.conn, &request_id)
}

fn transition_request(
    store: &Store,
    request_id: &str,
    next: LibraryRequestStatus,
    note: &str,
    now: DateTime<Utc>,
) -> StoreResult<LibraryRequestDetail> {
    let tx = store.begin_immediate()?;
    let (action, status): (String, String) = tx
        .query_row(
            "SELECT action, status FROM library_request WHERE id = ?1",
            [request_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or(StoreError::NotFound("找不到指定的管理申请，请刷新列表。"))?;
    let current = LibraryRequestStatus::from_db(&status)?;
    let allowed = match next {
        LibraryRequestStatus::Reviewed => matches!(current, LibraryRequestStatus::Requested),
        LibraryRequestStatus::Approved => matches!(
            current,
            LibraryRequestStatus::Requested | LibraryRequestStatus::Reviewed
        ),
        LibraryRequestStatus::Rejected | LibraryRequestStatus::Cancelled => matches!(
            current,
            LibraryRequestStatus::Requested
                | LibraryRequestStatus::Reviewed
                | LibraryRequestStatus::Approved
        ),
        _ => false,
    };
    if !allowed {
        return Err(StoreError::StaleTarget);
    }
    let action_kind = LibraryActionKind::from_db(&action)?;
    let targets = load_request_targets(&tx, request_id)?;
    let impact = if matches!(
        next,
        LibraryRequestStatus::Reviewed | LibraryRequestStatus::Approved
    ) {
        let preview = preview_action(&tx, action_kind, &targets)?;
        if !preview.can_request {
            return Err(StoreError::Domain(
                "目标动作状态已变化，请刷新预览后重新申请。",
            ));
        }
        preview.impact
    } else {
        serde_json::from_str(&tx.query_row(
            "SELECT impact_json FROM library_request WHERE id = ?1",
            [request_id],
            |row| row.get::<_, String>(0),
        )?)?
    };
    let timestamp = format_ts(now);
    let affected = tx.execute(
        "UPDATE library_request SET status = ?1, impact_json = ?2, impact_hash = ?3, resolution_note = ?4 \
         WHERE id = ?5 AND status = ?6",
        params![
            next.as_str(),
            serde_json::to_string(&impact)?,
            impact.hash,
            note,
            request_id,
            status,
        ],
    )?;
    if affected != 1 {
        return Err(StoreError::StaleTarget);
    }
    tx.execute(
        "INSERT INTO library_request_event (id, request_id, kind, occurred_at, note, impact_hash, impact_json) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            Uuid::new_v4().to_string(),
            request_id,
            next.as_str(),
            timestamp,
            note,
            impact.hash,
            serde_json::to_string(&impact)?,
        ],
    )?;
    let verb = match next {
        LibraryRequestStatus::Reviewed => "复核",
        LibraryRequestStatus::Approved => "批准",
        LibraryRequestStatus::Rejected => "驳回",
        LibraryRequestStatus::Cancelled => "取消",
        _ => unreachable!(),
    };
    for target in &targets {
        insert_audit(
            &tx,
            now,
            match next {
                LibraryRequestStatus::Reviewed => "request_reviewed",
                LibraryRequestStatus::Approved => "request_approved",
                LibraryRequestStatus::Rejected => "request_rejected",
                LibraryRequestStatus::Cancelled => "request_cancelled",
                _ => unreachable!(),
            },
            Some(&target.exercise_key),
            Some(&target.content_sha256),
            Some(request_id),
            None,
            &format!("{verb}动作管理申请（「{}」）", target.pin.name),
            &json!({"note": note, "impactHash": impact.hash}),
        )?;
    }
    tx.commit()?;
    load_request_detail(&store.conn, request_id)
}

pub fn review_library_request(
    store: &Store,
    request_id: &str,
    note: &str,
    now: DateTime<Utc>,
) -> StoreResult<LibraryRequestDetail> {
    transition_request(store, request_id, LibraryRequestStatus::Reviewed, note, now)
}

pub fn approve_library_request(
    store: &Store,
    request_id: &str,
    note: &str,
    now: DateTime<Utc>,
) -> StoreResult<LibraryRequestDetail> {
    transition_request(store, request_id, LibraryRequestStatus::Approved, note, now)
}

pub fn reject_library_request(
    store: &Store,
    request_id: &str,
    note: &str,
    now: DateTime<Utc>,
) -> StoreResult<LibraryRequestDetail> {
    transition_request(store, request_id, LibraryRequestStatus::Rejected, note, now)
}

pub fn cancel_library_request(
    store: &Store,
    request_id: &str,
    note: &str,
    now: DateTime<Utc>,
) -> StoreResult<LibraryRequestDetail> {
    transition_request(
        store,
        request_id,
        LibraryRequestStatus::Cancelled,
        note,
        now,
    )
}

pub fn apply_library_request(
    store: &Store,
    request_id: &str,
    expected_impact_hash: &str,
    now: DateTime<Utc>,
) -> StoreResult<LibraryRequestDetail> {
    let tx = store.begin_immediate()?;
    let (action, status, impact_hash, impact_json): (String, String, String, String) = tx
        .query_row(
            "SELECT action, status, impact_hash, impact_json FROM library_request WHERE id = ?1",
            [request_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()?
        .ok_or(StoreError::NotFound("找不到指定的管理申请，请刷新列表。"))?;
    if LibraryRequestStatus::from_db(&status)? != LibraryRequestStatus::Approved
        || impact_hash != expected_impact_hash
    {
        return Err(StoreError::StaleTarget);
    }
    let action_kind = LibraryActionKind::from_db(&action)?;
    let targets = load_request_targets(&tx, request_id)?;
    let preview = preview_action(&tx, action_kind, &targets)?;
    if !preview.can_request || preview.impact.hash != expected_impact_hash {
        return Err(StoreError::StaleTarget);
    }
    let timestamp = format_ts(now);
    for target in &targets {
        match action_kind {
            LibraryActionKind::Removal => {
                tx.execute(
                    "UPDATE library_version SET removed_at = ?1, enabled = 0, reviewed = 0 WHERE content_sha256 = ?2",
                    params![timestamp, target.content_sha256],
                )?;
                let mut stmt = tx.prepare(
                    "SELECT id FROM library_review WHERE content_sha256 = ?1 AND status != 'revoked'",
                )?;
                let review_ids = stmt
                    .query_map([&target.content_sha256], |row| row.get::<_, String>(0))?
                    .collect::<Result<Vec<_>, _>>()?;
                for review_id in review_ids {
                    tx.execute(
                        "UPDATE library_review SET status = 'revoked', revoked_at = ?1, revoke_reason = '动作版本已移除' WHERE id = ?2",
                        params![timestamp, review_id],
                    )?;
                    tx.execute(
                        "INSERT INTO library_review_event (id, review_id, kind, occurred_at, note) VALUES (?1, ?2, 'revoked', ?3, '动作版本已移除')",
                        params![Uuid::new_v4().to_string(), review_id, timestamp],
                    )?;
                }
            }
            LibraryActionKind::Restore => {
                if !target.pin.text_complete() {
                    return Err(StoreError::Domain("动作指导文字不完整，无法恢复。"));
                }
                verify_pin_images(&tx, &target.pin, target.origin)?;
                tx.execute(
                    "UPDATE library_version SET removed_at = NULL, enabled = 0, reviewed = 0 WHERE content_sha256 = ?1",
                    [&target.content_sha256],
                )?;
            }
        }
        insert_audit(
            &tx,
            now,
            match action_kind {
                LibraryActionKind::Removal => "removal_applied",
                LibraryActionKind::Restore => "restore_applied",
            },
            Some(&target.exercise_key),
            Some(&target.content_sha256),
            Some(request_id),
            None,
            &format!(
                "已{}动作「{}」（v{}）",
                if action_kind == LibraryActionKind::Removal {
                    "移除"
                } else {
                    "恢复"
                },
                target.pin.name,
                target.pin.content.version
            ),
            &json!({"impactHash": expected_impact_hash}),
        )?;
    }
    tx.execute(
        "UPDATE library_request SET status = 'applied', applied_at = ?1 WHERE id = ?2 AND status = 'approved'",
        params![timestamp, request_id],
    )?;
    tx.execute(
        "INSERT INTO library_request_event (id, request_id, kind, occurred_at, note, impact_hash, impact_json) \
         VALUES (?1, ?2, 'applied', ?3, '影响复核一致，已应用', ?4, ?5)",
        params![
            Uuid::new_v4().to_string(),
            request_id,
            timestamp,
            expected_impact_hash,
            impact_json,
        ],
    )?;
    tx.commit()?;
    load_request_detail(&store.conn, request_id)
}

// ---------------------------------------------------------------------------
// External content review
// ---------------------------------------------------------------------------

fn read_review_row(row: &Row<'_>) -> rusqlite::Result<ExerciseReviewRecord> {
    Ok(ExerciseReviewRecord {
        id: row.get(0)?,
        exercise_ref: row.get(1)?,
        conclusion: row.get(2)?,
        status: ReviewStatus::from_db(&row.get::<_, String>(3)?)?,
        reviewer: row.get(4)?,
        occurred_at: row.get(5)?,
        confirmed_at: row.get(6)?,
        response_text: row.get(7)?,
        attachment_name: row.get(8)?,
        attachment_sha256: row.get(9)?,
        revoked_at: row.get(10)?,
        revoke_reason: row.get(11)?,
    })
}

const REVIEW_SELECT: &str = "\
    SELECT r.id, r.content_sha256, r.conclusion, r.status, r.reviewer, r.occurred_at, \
    r.confirmed_at, r.response_text, a.file_name, r.attachment_sha256, r.revoked_at, r.revoke_reason \
    FROM library_review r LEFT JOIN library_review_attachment a ON a.sha256 = r.attachment_sha256";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseReviewList {
    pub items: Vec<ExerciseReviewRecord>,
}

pub fn list_exercise_reviews(store: &Store, reference: &str) -> StoreResult<ExerciseReviewList> {
    let mut stmt = store.conn.prepare(&format!(
        "{REVIEW_SELECT} WHERE r.content_sha256 = ?1 ORDER BY r.created_at DESC, r.id DESC"
    ))?;
    let items = stmt
        .query_map([reference], read_review_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ExerciseReviewList { items })
}

pub fn save_exercise_review(
    store: &Store,
    input: ReviewInput,
    now: DateTime<Utc>,
) -> StoreResult<ExerciseReviewRecord> {
    validate_event_date(input.occurred_at.as_deref())?;
    if input.reviewer.trim().is_empty() {
        return Err(StoreError::Domain("请填写审核来源或审核人。"));
    }
    if input.response_text.trim().is_empty() {
        return Err(StoreError::Domain("请保留审核者的原始答复，不能留空。"));
    }
    let attachment = match &input.attachment {
        Some(file) => {
            if file.file_name.trim().is_empty() {
                return Err(StoreError::Domain("审核附件缺少文件名。"));
            }
            if file.data.is_empty() || file.data.len() > MAX_ATTACHMENT_BYTES {
                return Err(StoreError::Domain("审核附件不能超过 8 MiB，且不能为空。"));
            }
            Some((
                file.file_name.trim().to_owned(),
                file.data.clone(),
                sha256_hex(&file.data),
            ))
        }
        None => None,
    };
    let tx = store.begin_immediate()?;
    let record = load_version(&tx, &input.exercise_ref)?
        .ok_or(StoreError::NotFound("找不到指定的动作版本，请重新选择。"))?;
    if record.removed_at.is_some() {
        return Err(StoreError::Domain("该动作版本已移除，不能新增有效审核。"));
    }
    verify_pin_images(&tx, &record.pin, record.origin)?;
    let timestamp = format_ts(now);
    ensure_version_row(&tx, &record, &timestamp)?;
    if let Some((file_name, data, sha256)) = &attachment {
        tx.execute(
            "INSERT OR IGNORE INTO library_review_attachment (sha256, file_name, bytes, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![sha256, file_name, data, timestamp],
        )?;
    }
    let review_id = Uuid::new_v4().to_string();
    let conclusion = input.conclusion.as_str();
    tx.execute(
        "INSERT INTO library_review \
         (id, content_sha256, conclusion, status, reviewer, occurred_at, confirmed_at, response_text, attachment_sha256, created_at) \
         VALUES (?1, ?2, ?3, ?3, ?4, ?5, ?6, ?7, ?8, ?6)",
        params![
            review_id,
            input.exercise_ref,
            conclusion,
            input.reviewer.trim(),
            input.occurred_at.as_deref().map(str::trim).filter(|s| !s.is_empty()),
            timestamp,
            input.response_text,
            attachment.as_ref().map(|(_, _, sha256)| sha256),
        ],
    )?;
    tx.execute(
        "INSERT INTO library_review_event (id, review_id, kind, occurred_at, note) VALUES (?1, ?2, 'recorded', ?3, ?4)",
        params![Uuid::new_v4().to_string(), review_id, timestamp, input.response_text],
    )?;
    tx.execute(
        "UPDATE library_version SET reviewed = ?1 WHERE content_sha256 = ?2",
        params![
            input.conclusion == ReviewConclusion::Approved,
            input.exercise_ref
        ],
    )?;
    insert_audit(
        &tx,
        now,
        "review_recorded",
        Some(&record.exercise_key),
        Some(&input.exercise_ref),
        None,
        Some(&review_id),
        &format!("记录「{}」的外部审核", record.pin.name),
        &json!({"conclusion": conclusion, "reviewer": input.reviewer.trim(), "occurredAt": input.occurred_at}),
    )?;
    tx.commit()?;
    let mut stmt = store
        .conn
        .prepare(&format!("{REVIEW_SELECT} WHERE r.id = ?1"))?;
    stmt.query_row([&review_id], read_review_row)
        .map_err(StoreError::from)
}

pub fn revoke_exercise_review(
    store: &Store,
    review_id: &str,
    reason: &str,
    now: DateTime<Utc>,
) -> StoreResult<ExerciseReviewRecord> {
    let tx = store.begin_immediate()?;
    let (reference, status): (String, String) = tx
        .query_row(
            "SELECT content_sha256, status FROM library_review WHERE id = ?1",
            [review_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or(StoreError::NotFound("找不到指定的审核记录。"))?;
    if status == "revoked" {
        return Err(StoreError::StaleTarget);
    }
    let timestamp = format_ts(now);
    let note = if reason.trim().is_empty() {
        "用户撤销审核结论"
    } else {
        reason.trim()
    };
    tx.execute(
        "UPDATE library_review SET status = 'revoked', revoked_at = ?1, revoke_reason = ?2 WHERE id = ?3 AND status != 'revoked'",
        params![timestamp, note, review_id],
    )?;
    tx.execute(
        "INSERT INTO library_review_event (id, review_id, kind, occurred_at, note) VALUES (?1, ?2, 'revoked', ?3, ?4)",
        params![Uuid::new_v4().to_string(), review_id, timestamp, note],
    )?;
    let has_approved: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM library_review WHERE content_sha256 = ?1 AND status = 'approved')",
        [&reference],
        |row| row.get(0),
    )?;
    let record = load_version(&tx, &reference)?;
    tx.execute(
        "UPDATE library_version SET reviewed = ?1 WHERE content_sha256 = ?2",
        params![has_approved, reference],
    )?;
    if let Some(record) = record {
        insert_audit(
            &tx,
            now,
            "review_revoked",
            Some(&record.exercise_key),
            Some(&reference),
            None,
            Some(review_id),
            &format!("撤销「{}」的外部审核", record.pin.name),
            &json!({"reason": note}),
        )?;
    }
    tx.commit()?;
    let mut stmt = store
        .conn
        .prepare(&format!("{REVIEW_SELECT} WHERE r.id = ?1"))?;
    stmt.query_row([review_id], read_review_row)
        .map_err(StoreError::from)
}
