use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use chrono::Utc;
use image::ImageFormat;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Store;
use super::training::{StoreError, StoreResult};
use crate::catalog::{
    Card, Detail, ExerciseCategory, ExerciseOrigin, ImageRef, Page, Search, Size, bundled,
    position_from_key, position_key, position_label,
};
use crate::exchange::sha256_hex;
use crate::exercise_file::{ExerciseFile, MAX_IMAGE_BYTES, PreparedImage, decode_image, png_bytes};
use crate::prescription::{
    AssetAvailability, AssetPin, ClassificationPin, ContentPin, ExercisePin, ExerciseRef,
    ExerciseSource, VariantRole, is_sha256,
};

const MISSING_IMAGE_REASON: &str = "示意图不可用，仍可阅读文字指导。";

// Prior review records remain readable by historical evidence exports.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewStatus {
    Approved,
    InsufficientInformation,
    Rejected,
    Revoked,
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

struct VersionRecord {
    content_sha256: String,
    exercise_key: String,
    origin: ExerciseOrigin,
    category: ExerciseCategory,
    aliases: Vec<String>,
    secondary_areas: Vec<String>,
    pin: ExercisePin,
    removed_at: Option<String>,
}

impl VersionRecord {
    fn unavailable_reason(&self) -> Option<String> {
        if self.removed_at.is_some() {
            return Some("该动作版本已移除，不能用于新计划或训练。".to_owned());
        }
        self.pin
            .validate_guidance(&self.secondary_areas)
            .err()
            .map(str::to_owned)
    }

    fn picture(&self, size: Size) -> ImageRef {
        let Some(asset) = self.pin.assets.first().filter(|asset| asset.is_usable()) else {
            return ImageRef::unavailable();
        };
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

    fn card(&self) -> Card {
        let position = self.pin.classification.starting_position_class;
        let unavailable_reason = self.unavailable_reason();
        Card {
            exercise_ref: self.content_sha256.clone(),
            name: self.pin.name.clone(),
            primary_areas: self.pin.body_areas.clone(),
            position: position_label(position).to_owned(),
            thumbnail: self.picture(Size::Thumbnail),
            origin: self.origin,
            category: self.category,
            secondary_areas: self.secondary_areas.clone(),
            eligible: unavailable_reason.is_none(),
            unavailable_reason,
        }
    }
}

const VERSION_SELECT: &str = "\
    SELECT content_sha256, exercise_key, origin, category, aliases_json, secondary_areas_json, \
    pin_json, reviewed, removed_at FROM library_version";

fn read_version_row(row: &Row<'_>) -> rusqlite::Result<VersionRecord> {
    let origin = match row.get::<_, String>(2)?.as_str() {
        "bundled" => ExerciseOrigin::Bundled,
        "custom" => ExerciseOrigin::Custom,
        _ => return Err(rusqlite::Error::InvalidQuery),
    };
    let category = match row.get::<_, String>(3)?.as_str() {
        "main" => ExerciseCategory::Main,
        "supporting" => ExerciseCategory::Supporting,
        _ => return Err(rusqlite::Error::InvalidQuery),
    };
    let mut pin: ExercisePin = serde_json::from_str(&row.get::<_, String>(6)?)
        .map_err(|_| rusqlite::Error::InvalidQuery)?;
    let removed_at = row.get::<_, Option<String>>(8)?;
    pin.reviewed = row.get::<_, bool>(7)? && removed_at.is_none();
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
        removed_at,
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
        removed_at: None,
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
        "INSERT INTO library_version \
         (content_sha256, exercise_key, origin, content_id, version, category, aliases_json, secondary_areas_json, pin_json, enabled, reviewed, removed_at, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 1, 0, NULL, ?10) ON CONFLICT(content_sha256) DO NOTHING",
        params![
            record.content_sha256,
            record.exercise_key,
            record.origin.as_str(),
            record.pin.content.id,
            record.pin.content.version,
            record.category.as_str(),
            serde_json::to_string(&record.aliases)?,
            serde_json::to_string(&record.secondary_areas)?,
            serde_json::to_string(&record.pin)?,
            now,
        ],
    )?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Asset verification & eligibility / freezing
// ---------------------------------------------------------------------------

fn frozen_thumbnail(bytes: &[u8]) -> StoreResult<Vec<u8>> {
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
    let image = decode_image(bytes, ImageFormat::Png)?;
    png_bytes(&image.thumbnail(320, 320)).map_err(Into::into)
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
    let decoded = decode_image(&bytes, ImageFormat::Png)?;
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
                if catalog.image(&asset.sha256, Size::Original).is_err() {
                    // An update may retire the bundled image, never the exact frozen pair.
                    let frozen: bool = conn.query_row(
                        "SELECT EXISTS(SELECT 1 FROM library_frozen_asset WHERE content_sha256=?1 AND asset_sha256=?2)",
                        params![pin.content.sha256, asset.sha256],
                        |row| row.get(0),
                    )?;
                    if !frozen {
                        return Err(StoreError::Domain(
                            "找不到该版本的冻结示意图，请重新选择动作。",
                        ));
                    }
                    verify_custom_asset(conn, asset)?;
                }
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

/// Validates that the exact version (`content.sha256`) is not removed,
/// text-complete and image-valid, and optionally freezes its pin and deduped assets inside
/// the caller's transaction (`freeze = true`).
pub fn eligible_pin(conn: &Connection, reference: &str, freeze: bool) -> StoreResult<ExercisePin> {
    let mut record = load_version(conn, reference)?
        .ok_or(StoreError::NotFound("找不到指定的动作，请重新选择。"))?;
    if record.removed_at.is_some() {
        return Err(StoreError::Domain(
            "该动作版本已移除，不能用于新计划或训练。",
        ));
    }
    record.pin.validate_guidance(&record.secondary_areas)?;
    verify_pin_images(conn, &record.pin, record.origin)?;
    // Older frozen prescriptions require this flag. It denotes validated use, not a separate user action.
    record.pin.enabled = true;
    let pin = &record.pin;
    if freeze {
        let now = Utc::now().to_rfc3339();
        if record.origin == ExerciseOrigin::Bundled {
            // The frozen pin references a library_version row even on first use.
            ensure_version_row(conn, &record, &now)?;
            let catalog = bundled().ok_or(StoreError::Domain("内置动作资源加载失败。"))?;
            for asset in pin.assets.iter().filter(|asset| asset.is_usable()) {
                if conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM library_asset WHERE sha256 = ?1)",
                    [&asset.sha256],
                    |row| row.get::<_, bool>(0),
                )? {
                    continue;
                }
                // The build already decoded the embedded PNG and generated its thumbnail.
                let image = |size| {
                    catalog
                        .image(&asset.sha256, size)
                        .map_err(|_| StoreError::Domain("内置示意图资源不可用，无法冻结。"))
                };
                let original = image(Size::Original)?;
                if original.len() > MAX_IMAGE_BYTES || sha256_hex(original) != asset.sha256 {
                    return Err(StoreError::Domain(
                        "内置示意图大小或指纹校验失败，无法冻结。",
                    ));
                }
                let (width, height) = image::ImageReader::with_format(
                    std::io::Cursor::new(original),
                    ImageFormat::Png,
                )
                .into_dimensions()
                .map_err(|_| StoreError::Domain("内置示意图尺寸无效，无法冻结。"))?;
                let thumb = image(Size::Thumbnail)?;
                conn.execute(
                    "INSERT INTO library_asset (sha256, bytes, thumbnail, width, height, created_at) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![asset.sha256, original, thumb, width, height, now],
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
    Ok(record.pin)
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
            frozen_thumbnail(&bytes)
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

// Mutations must address the exact card still visible in the current root.
fn current_custom<'a>(
    records: &'a [VersionRecord],
    reference: &str,
) -> StoreResult<&'a VersionRecord> {
    let record = records
        .iter()
        .find(|row| row.content_sha256 == reference)
        .ok_or(StoreError::StaleTarget)?;
    if record.origin != ExerciseOrigin::Custom {
        return Err(StoreError::Domain("内置动作不能替换或删除。"));
    }
    Ok(record)
}

pub fn delete_exercise(store: &Store, reference: &str) -> StoreResult<()> {
    let tx = store.begin_immediate()?;
    let records = load_all_records(&tx)?;
    let record = current_custom(&records, reference)?;
    // Hide the whole identity, not just the latest revision. Unlike legacy removal,
    // hiding must not invalidate a plan's pinned reference or subsequent sessions.
    tx.execute(
        "INSERT INTO library_audit_event (id, occurred_at, action, exercise_key, exercise_ref, summary, details_json) \
         VALUES (?1, ?2, 'custom_hidden', ?3, ?4, '从动作库删除自定义动作', '{}')",
        params![Uuid::new_v4().to_string(), Utc::now().to_rfc3339(), record.exercise_key, reference],
    )?;
    tx.commit()?;
    Ok(())
}

pub fn import_exercise(
    store: &Store,
    input: ExerciseFile,
    image: PreparedImage,
    replace_ref: Option<&str>,
) -> StoreResult<String> {
    let tx = store.begin_immediate()?;
    let records = load_all_records(&tx)?;
    let previous = replace_ref
        .map(|reference| current_custom(&records, reference))
        .transpose()?;
    let name = input.name.trim().to_lowercase();
    if records.iter().any(|row| {
        Some(row.content_sha256.as_str()) != replace_ref
            && row.pin.name.trim().to_lowercase() == name
    }) {
        return Err(StoreError::Domain(
            "动作库已有同名动作，请修改指导中的动作名称或在原动作详情中替换图文。",
        ));
    }
    let (key, version) = if let Some(old) = previous {
        let next = tx.query_row("SELECT MAX(version) + 1 FROM library_version WHERE origin = 'custom' AND exercise_key = ?1", [&old.exercise_key], |row| row.get::<_,u32>(0))?;
        (old.exercise_key.clone(), next)
    } else {
        (format!("custom.{}", Uuid::new_v4()), 1)
    };
    let asset = AssetPin {
        path: format!("images/custom/{}.png", image.sha256),
        sha256: image.sha256,
        caption: format!("{}动作示意图", input.name),
        required: true,
        availability: AssetAvailability::Available,
    };
    let mut pin = ExercisePin {
        exercise_ref: ExerciseRef {
            source: ExerciseSource::Custom,
            key: key.clone(),
        },
        name: input.name,
        content: ContentPin {
            id: format!("training-feedback.{key}.zh-CN"),
            version,
            sha256: String::new(),
        },
        body_areas: input.primary,
        classification: ClassificationPin {
            family_key: None,
            variant_role: VariantRole::Standalone,
            variant_order: 1,
            parent_exercise: None,
            starting_position_class: input.position,
        },
        guidance: input.guidance,
        assets: vec![asset],
        enabled: true,
        reviewed: false,
        counting: input.counting,
        supporting: input.category == ExerciseCategory::Supporting,
    };
    if let Some(old) = previous {
        pin.classification = old.pin.classification.clone();
        pin.classification.starting_position_class = input.position;
    }
    pin.validate_guidance(&input.secondary)?;
    // Hash immutable content only, never review/enable state or the hash itself.
    pin.content.sha256 = sha256_hex(&serde_json::to_vec(&(
        &pin.exercise_ref,
        version,
        &pin.name,
        input.category,
        &pin.body_areas,
        &input.secondary,
        &pin.classification,
        &pin.guidance,
        &pin.counting,
        &pin.assets,
    ))?);
    let record = VersionRecord {
        content_sha256: pin.content.sha256.clone(),
        exercise_key: key,
        origin: ExerciseOrigin::Custom,
        category: input.category,
        aliases: previous.map(|old| old.aliases.clone()).unwrap_or_default(),
        secondary_areas: input.secondary,
        pin,
        removed_at: None,
    };
    let now = Utc::now().to_rfc3339();
    let asset = &record.pin.assets[0];
    let inserted = tx.execute(
        "INSERT INTO library_asset (sha256, bytes, thumbnail, width, height, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT(sha256) DO NOTHING",
        params![
            asset.sha256,
            image.png,
            image.thumbnail,
            image.width,
            image.height,
            now
        ],
    )?;
    if inserted == 0 {
        verify_custom_asset(&tx, asset)?;
    }
    ensure_version_row(&tx, &record, &now)?;
    tx.execute(
        "INSERT INTO library_version_asset (content_sha256, asset_sha256, path) VALUES (?1, ?2, ?3)",
        params![record.content_sha256, asset.sha256, asset.path],
    )?;
    tx.commit()?;
    Ok(record.content_sha256)
}

fn load_all_records(conn: &Connection) -> StoreResult<Vec<VersionRecord>> {
    let mut stmt = conn.prepare(&format!(
        "{VERSION_SELECT} WHERE origin <> 'custom' OR NOT EXISTS (\
            SELECT 1 FROM library_audit_event e WHERE e.action = 'custom_hidden' \
            AND e.exercise_key = library_version.exercise_key) \
         ORDER BY origin, exercise_key, enabled DESC, version DESC"
    ))?;
    let persisted = stmt
        .query_map([], read_version_row)?
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen_bundled = HashSet::new();
    let mut records: Vec<VersionRecord> = Vec::new();
    for record in persisted {
        if record.origin == ExerciseOrigin::Bundled {
            // Retired versions remain addressable by existing plans, not new selections.
            if bundled().is_some_and(|c| c.entry(&record.content_sha256).is_err()) {
                continue;
            }
            seen_bundled.insert(record.content_sha256.clone());
        }
        if record.removed_at.is_some() {
            continue;
        }
        // Show one entry per legacy action, preferring its prior selection. Existing
        // plans still resolve all versions directly by content hash.
        if records.last().is_some_and(|last| {
            last.origin == record.origin && last.exercise_key == record.exercise_key
        }) {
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

    let mut records = load_all_records(&store.conn)?;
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
    let items = page_records.iter().map(VersionRecord::card).collect();
    let next_cursor = (end < records.len()).then(|| format!("{scope}:{end}"));
    Ok(Page { items, next_cursor })
}

pub fn detail(store: &Store, reference: &str) -> StoreResult<Detail> {
    let record = load_version(&store.conn, reference)?
        .ok_or(StoreError::NotFound("找不到指定的动作版本，请重新选择。"))?;
    let mut card = record.card();
    if card.eligible && verify_pin_images(&store.conn, &record.pin, record.origin).is_err() {
        card.eligible = false;
        card.unavailable_reason = Some(MISSING_IMAGE_REASON.to_owned());
    }
    Ok(Detail {
        original: match record.picture(Size::Original) {
            ImageRef::Unavailable { .. } if card.eligible => record
                .pin
                .assets
                .first()
                .map(|asset| ImageRef::Frozen {
                    handle: asset.sha256.clone(),
                })
                .unwrap_or_else(ImageRef::unavailable),
            image => image,
        },
        card,
        caption: record
            .pin
            .assets
            .first()
            .map(|asset| asset.caption.clone())
            .unwrap_or_else(|| "动作示意图".to_owned()),
        counting: record.pin.counting,
        guidance: record.pin.guidance,
    })
}

pub fn list_exercise_facets(store: &Store) -> StoreResult<ExerciseFacets> {
    let records = load_all_records(&store.conn)?;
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
