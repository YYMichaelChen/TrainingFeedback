//! Phase 10 storage coordination: standalone plan import/export and evidence v1 bundles.
//! No schema changes: reads existing plan/session pins, frozen assets and review rows.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use rusqlite::OptionalExtension;

use super::Store;
use super::library::frozen_image;
use super::plans::{PlanEditorData, StandalonePlanPreview};
use super::training::{StoreError, StoreResult};
use crate::exchange::{
    self, EvidenceAsset, EvidenceAttachment, EvidenceDocument, EvidenceOccurrence, EvidencePreview,
    EvidenceReview, EvidenceReviewEvent, EvidenceScope, EvidenceSession, EvidenceSessionSummary,
    ExportedFile, PlanExportIntent, PlanExportPreview, PlanTemplate, StandalonePlanEnvelope,
    ZipEntry,
};
use crate::plan_draft::{
    ExecutionMode, RawAction, RawDose, RawGroup, RawMember, RawPlanDraft, RawPlanItem,
};
use crate::prescription::{ExercisePin, Mode, PlanItem, Prescription};
use crate::session::SessionEventKind;

mod evidence;
mod plans;

fn export_image(conn: &rusqlite::Connection, hash: &str, draft: bool) -> StoreResult<Vec<u8>> {
    if !draft {
        return frozen_image(conn, hash);
    }
    if let Some(data) =
        crate::catalog::bundled().and_then(|c| c.image(hash, crate::catalog::Size::Original).ok())
    {
        return Ok(data.to_vec());
    }
    let bytes: Vec<u8> = conn.query_row(
        "SELECT bytes FROM library_asset WHERE sha256=?1",
        [hash],
        |r| r.get(0),
    )?;
    if exchange::sha256_hex(&bytes) != hash {
        return Err(StoreError::StaleTarget);
    }
    Ok(bytes)
}

fn collect_frozen_asset(
    conn: &rusqlite::Connection,
    draft: bool,
    sha256: &str,
    caption: &str,
    exercise_key: &str,
    assets: &mut BTreeMap<String, EvidenceAsset>,
    missing_images: &mut Vec<String>,
    entries: &mut Vec<ZipEntry>,
    warnings: &mut Vec<String>,
) -> StoreResult<()> {
    if let Some(existing) = assets.get_mut(sha256) {
        if !caption.is_empty() && !existing.captions.contains(&caption.to_owned()) {
            existing.captions.push(caption.to_owned());
        }
        if !existing.exercise_refs.contains(&exercise_key.to_owned()) {
            existing.exercise_refs.push(exercise_key.to_owned());
        }
        return Ok(());
    }
    match export_image(conn, sha256, draft) {
        Ok(bytes) => {
            let is_png = bytes.starts_with(b"\x89PNG\r\n\x1a\n");
            let byte_count = bytes.len();
            if is_png {
                entries.push(ZipEntry {
                    path: format!("assets/{sha256}.png"),
                    bytes,
                });
                exchange::zip_size(entries)?;
            }
            let status = if is_png { "available" } else { "invalid" };
            if !is_png {
                missing_images.push(format!("{exercise_key} ({sha256})"));
                warnings.push(format!(
                    "动作「{exercise_key}」的图片不是有效 PNG，已标记为无效。"
                ));
            }
            assets.insert(
                sha256.to_owned(),
                EvidenceAsset {
                    sha256: sha256.to_owned(),
                    path: format!("assets/{sha256}.png"),
                    media_type: "image/png",
                    bytes: byte_count,
                    status,
                    captions: (!caption.is_empty())
                        .then(|| caption.to_owned())
                        .into_iter()
                        .collect(),
                    exercise_refs: vec![exercise_key.to_owned()],
                },
            );
        }
        Err(StoreError::NotFound(_) | StoreError::Domain(_)) => {
            missing_images.push(format!("{exercise_key} ({sha256})"));
            warnings.push(format!(
                "动作「{exercise_key}」的图片缺失或指纹不符，未用其他图片替代。"
            ));
            assets.insert(
                sha256.to_owned(),
                EvidenceAsset {
                    sha256: sha256.to_owned(),
                    path: format!("assets/{sha256}.png"),
                    media_type: "image/png",
                    bytes: 0,
                    status: "missing",
                    captions: (!caption.is_empty())
                        .then(|| caption.to_owned())
                        .into_iter()
                        .collect(),
                    exercise_refs: vec![exercise_key.to_owned()],
                },
            );
        }
        Err(other) => return Err(other),
    }
    Ok(())
}

fn manifest_entry(files: &[ExportedFile], now: DateTime<Utc>) -> StoreResult<ZipEntry> {
    let manifest = serde_json::to_vec_pretty(&serde_json::json!({
        "exportedAt": now.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        "files": files,
    }))?;
    Ok(ZipEntry {
        path: "manifest.json".to_owned(),
        bytes: manifest,
    })
}
