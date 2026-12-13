//! Phase 10 storage coordination: standalone plan import/export and evidence v1 bundles.
//! No schema changes: reads existing plan/session pins, frozen assets and review rows.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use rusqlite::OptionalExtension;

use super::Store;
use super::library::frozen_image;
use super::plans::{
    ExecutionMode, PlanEditorData, RawAction, RawDose, RawGroup, RawMember, RawPlanDraft,
    RawPlanItem, StandalonePlanPreview,
};
use super::training::{StoreError, StoreResult};
use crate::exchange::{
    self, EvidenceAsset, EvidenceAttachment, EvidenceDocument, EvidenceOccurrence, EvidencePreview,
    EvidenceReview, EvidenceReviewEvent, EvidenceScope, EvidenceSession, EvidenceSessionSummary,
    ExportedFile, PlanExportIntent, PlanExportPreview, StandalonePlanEnvelope, ZipEntry,
};
use crate::prescription::{ExercisePin, Mode, PlanItem, Prescription};
use crate::session::SessionEventKind;

impl Store {
    /// Read-only validation of one picked UTF-8 plan file (max 4 MiB).
    pub fn preview_plan_import(
        &self,
        file_name: &str,
        bytes: &[u8],
    ) -> StoreResult<StandalonePlanPreview> {
        let trimmed = file_name.trim();
        if trimmed.is_empty() || trimmed.len() > 512 {
            return Err(StoreError::Domain("导入文件名无效或过长。"));
        }
        if bytes.is_empty() || bytes.len() > exchange::MAX_IMPORT_BYTES {
            return Err(StoreError::Domain(
                "计划文件为空或超过 4 MiB 上限，未读取。",
            ));
        }
        let mut preview = self.validate_standalone_plan(bytes)?;
        preview.file_name =
            Some(exchange::safe_leaf_name(trimmed).unwrap_or_else(|| "import.json".to_owned()));
        Ok(preview)
    }

    /// Re-checks that the confirmed bytes match the previewed file, then lets the
    /// plan store re-validate the target version inside its immediate transaction
    /// and persist only a draft plus the untouched original bytes.
    pub fn confirm_plan_import(
        &self,
        file_name: Option<&str>,
        bytes: &[u8],
        expected_sha256: &str,
        now: DateTime<Utc>,
    ) -> StoreResult<PlanEditorData> {
        if bytes.len() > exchange::MAX_IMPORT_BYTES {
            return Err(StoreError::Domain("计划文件超过 4 MiB 上限，未保存。"));
        }
        if !expected_sha256.eq_ignore_ascii_case(&exchange::sha256_hex(bytes)) {
            return Err(StoreError::StaleTarget);
        }
        self.import_plan_draft(file_name, bytes, now)
    }

    pub fn preview_plan_export(
        &self,
        revision_id: &str,
        intent: PlanExportIntent,
        now: DateTime<Utc>,
    ) -> StoreResult<PlanExportPreview> {
        self.build_plan_payload(revision_id, intent, now)
            .map(|(preview, _)| preview)
    }

    pub fn export_plan_bundle(
        &self,
        revision_id: &str,
        intent: PlanExportIntent,
        expected_token: &str,
        now: DateTime<Utc>,
    ) -> StoreResult<Vec<u8>> {
        let (preview, mut entries) = self.build_plan_payload(revision_id, intent, now)?;
        if preview.preview_token != expected_token {
            return Err(StoreError::StaleTarget);
        }
        entries.push(manifest_entry(&preview.files, now)?);
        exchange::build_zip(&entries, now).map_err(StoreError::Domain)
    }

    /// Explicit template generation; nothing is written to disk until the user
    /// chooses to download/save the returned JSON or Markdown.
    pub fn plan_template(&self, _now: DateTime<Utc>) -> StoreResult<PlanExportPreview> {
        let envelope = exchange::plan_template();
        let json_text = serde_json::to_string_pretty(&envelope)?;
        let json_sha256 = exchange::sha256_hex(json_text.as_bytes());
        let warnings =
            vec!["模板中的示例动作尚未绑定动作库版本，导入前请在应用内替换并补全处方。".to_owned()];
        let markdown_text =
            exchange::render_plan_markdown(&envelope, None, None, None, &[], &warnings);
        let markdown_sha256 = exchange::sha256_hex(markdown_text.as_bytes());
        let mut files = vec![
            ExportedFile {
                path: "plan.json".to_owned(),
                sha256: json_sha256.clone(),
                bytes: json_text.len(),
            },
            ExportedFile {
                path: "plan.md".to_owned(),
                sha256: markdown_sha256.clone(),
                bytes: markdown_text.len(),
            },
        ];
        files.sort_by(|a, b| a.path.cmp(&b.path));
        let preview_token = exchange::content_token("plan-template-v1", &[json_text.as_bytes()]);
        Ok(PlanExportPreview {
            revision_id: None,
            plan_id: None,
            file_stem: "training-feedback-plan-template".to_owned(),
            bundle_file_name: "training-feedback-plan-template.zip".to_owned(),
            intent: PlanExportIntent::New,
            status: None,
            plan_code: None,
            source_version: None,
            target_base_number: None,
            name: envelope.plan.name.clone(),
            json_text,
            markdown_text,
            json_sha256,
            markdown_sha256,
            original_file_name: None,
            original_sha256: None,
            image_count: 0,
            missing_images: Vec::new(),
            warnings,
            files,
            preview_token,
        })
    }

    fn build_plan_payload(
        &self,
        revision_id: &str,
        intent: PlanExportIntent,
        _now: DateTime<Utc>,
    ) -> StoreResult<(PlanExportPreview, Vec<ZipEntry>)> {
        let data = self.get_plan_export(revision_id)?;
        let meta: Option<(u32, String)> = self
            .conn
            .query_row(
                "SELECT base_number, public_version FROM plan_revision_meta WHERE revision_id = ?1",
                [revision_id],
                |row| Ok((row.get::<_, i64>(0)? as u32, row.get(1)?)),
            )
            .optional()?;
        let active_code: Option<String> = self
            .conn
            .query_row(
                "SELECT m.public_version FROM training_plan_revision r \
                 JOIN plan_revision_meta m ON m.revision_id = r.id \
                 WHERE r.plan_id = ?1 AND r.status = 'active'",
                [&data.plan_id],
                |row| row.get(0),
            )
            .optional()?;
        let source_version = meta
            .as_ref()
            .map(|(_, code)| code.clone())
            .or_else(|| (!data.plan_code.trim().is_empty()).then(|| data.plan_code.clone()));

        let (target_base_number, plan_code) = match intent {
            PlanExportIntent::New => (None, None),
            PlanExportIntent::Upgrade => {
                let base = meta
                    .as_ref()
                    .map(|(base, _)| *base)
                    .ok_or(StoreError::Domain(
                        "该新建草稿尚未分配基础编号，请导出为新计划或在计划页先建立升级草稿。",
                    ))?;
                let code = active_code.ok_or(StoreError::Domain(
                    "找不到对应的已启用计划版本，无法导出升级文件。",
                ))?;
                (Some(base), Some(code))
            }
        };
        let change_description = (!data.prescription.rationale.trim().is_empty())
            .then(|| data.prescription.rationale.clone());
        let envelope = StandalonePlanEnvelope {
            schema: exchange::PLAN_SCHEMA,
            schema_version: exchange::EXCHANGE_SCHEMA_VERSION,
            intent,
            source_version: source_version.clone(),
            target_base_number,
            plan_code: plan_code.clone(),
            change_description,
            plan: prescription_to_raw(&data.prescription),
        };

        let mut assets: BTreeMap<String, EvidenceAsset> = BTreeMap::new();
        let mut missing_images = Vec::new();
        let mut warnings = Vec::new();
        let draft = data.status == super::training::PlanRevisionStatus::Draft;
        for pin in prescription_pins(&data.prescription) {
            for asset in &pin.assets {
                if asset.is_usable() {
                    collect_frozen_asset(
                        &self.conn,
                        draft,
                        &asset.sha256,
                        &asset.caption,
                        &pin.name,
                        &mut assets,
                        &mut missing_images,
                        &mut warnings,
                    )?;
                }
            }
        }
        let images: Vec<EvidenceAsset> = assets.into_values().collect();

        let json_text = serde_json::to_string_pretty(&envelope)?;
        let json_sha256 = exchange::sha256_hex(json_text.as_bytes());
        let original = data.original_bytes.as_ref().and_then(|bytes| {
            let name = data.original_file_name.as_deref()?;
            let leaf = exchange::safe_leaf_name(name)?;
            Some((leaf, bytes))
        });
        let original_sha256 = original
            .as_ref()
            .map(|(_, bytes)| exchange::sha256_hex(bytes));
        if data.original_bytes.is_some() && original.is_none() {
            warnings
                .push("原件文件名无效，未随包附带原件；JSON 与 Markdown 已正常导出。".to_owned());
        }
        let markdown_text = exchange::render_plan_markdown(
            &envelope,
            Some(data.status),
            original.as_ref().map(|(name, _)| name.as_str()),
            original_sha256.as_deref(),
            &images,
            &warnings,
        );
        let markdown_sha256 = exchange::sha256_hex(markdown_text.as_bytes());

        let mut entries = vec![
            ZipEntry {
                path: "plan.json".to_owned(),
                bytes: json_text.as_bytes().to_vec(),
            },
            ZipEntry {
                path: "plan.md".to_owned(),
                bytes: markdown_text.as_bytes().to_vec(),
            },
        ];
        if let Some((name, bytes)) = &original {
            entries.push(ZipEntry {
                path: format!("original/{name}"),
                bytes: bytes.to_vec(),
            });
        }
        for asset in &images {
            if asset.status == "available" {
                entries.push(ZipEntry {
                    path: asset.path.clone(),
                    bytes: export_image(&self.conn, &asset.sha256, draft)?,
                });
            }
        }

        let mut files = Vec::new();
        for entry in &entries {
            files.push(ExportedFile {
                path: entry.path.clone(),
                sha256: exchange::sha256_hex(&entry.bytes),
                bytes: entry.bytes.len(),
            });
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        let canonical = serde_json::to_vec(&(json_sha256.as_str(), &files))?;
        let preview_token = exchange::content_token("plan-export-v1", &[&canonical]);
        let file_stem = format!(
            "training-feedback-plan-{}",
            exchange::safe_stem(&data.name, "plan")
        );
        let bundle_file_name = format!("{file_stem}.zip");

        Ok((
            PlanExportPreview {
                revision_id: Some(data.revision_id),
                plan_id: Some(data.plan_id),
                file_stem,
                bundle_file_name,
                intent,
                status: Some(data.status),
                plan_code,
                source_version,
                target_base_number,
                name: data.name,
                json_text,
                markdown_text,
                json_sha256,
                markdown_sha256,
                original_file_name: original.as_ref().map(|(name, _)| name.clone()),
                original_sha256,
                image_count: images.iter().filter(|a| a.status == "available").count(),
                missing_images,
                warnings,
                files,
                preview_token,
            },
            entries,
        ))
    }

    pub fn preview_evidence_export(
        &self,
        session_ids: &[String],
        now: DateTime<Utc>,
    ) -> StoreResult<EvidencePreview> {
        self.build_evidence_payload(session_ids, now)
            .map(|(preview, _)| preview)
    }

    pub fn export_evidence_bundle(
        &self,
        session_ids: &[String],
        expected_token: &str,
        now: DateTime<Utc>,
    ) -> StoreResult<Vec<u8>> {
        let (preview, mut entries) = self.build_evidence_payload(session_ids, now)?;
        if preview.preview_token != expected_token {
            return Err(StoreError::StaleTarget);
        }
        entries.push(manifest_entry(&preview.files, now)?);
        exchange::build_zip(&entries, now).map_err(StoreError::Domain)
    }

    fn build_evidence_payload(
        &self,
        session_ids: &[String],
        now: DateTime<Utc>,
    ) -> StoreResult<(EvidencePreview, Vec<ZipEntry>)> {
        if session_ids.is_empty() {
            return Err(StoreError::Domain("请至少选择一场已结束的训练会话。"));
        }
        if session_ids.len() > exchange::MAX_EXPORT_SESSIONS {
            return Err(StoreError::Domain(
                "单次最多导出 50 场训练会话，请分批导出。",
            ));
        }
        let mut unique = BTreeSet::new();
        for id in session_ids {
            if id.trim().is_empty() || !unique.insert(id.as_str()) {
                return Err(StoreError::Domain(
                    "训练会话选择无效或重复，请刷新历史后重试。",
                ));
            }
        }
        let root_id: String = self.conn.query_row(
            "SELECT root_id FROM desktop_identity WHERE singleton = 1",
            [],
            |row| row.get(0),
        )?;
        let app_version = env!("CARGO_PKG_VERSION").to_owned();
        let mut warnings = Vec::new();
        let mut assets: BTreeMap<String, EvidenceAsset> = BTreeMap::new();
        let mut missing_images = Vec::new();
        let mut attachments: BTreeMap<String, EvidenceAttachment> = BTreeMap::new();
        let mut exercise_keys = BTreeSet::new();
        let mut all_content_hashes = BTreeSet::new();
        let mut entries = Vec::new();
        let mut sessions = Vec::with_capacity(session_ids.len());
        let mut summaries = Vec::with_capacity(session_ids.len());

        for session_id in session_ids {
            let session = self
                .get_session(session_id)?
                .ok_or(StoreError::NotFound("找不到所选训练会话，请刷新历史。"))?;
            if !session.status.is_terminal() {
                return Err(StoreError::Domain(
                    "只能导出已结束的训练会话；进行中或暂停的训练请先结束。",
                ));
            }
            let source_version: Option<String> = self
                .conn
                .query_row(
                    "SELECT m.public_version FROM training_plan_revision r \
                     JOIN plan_revision_meta m ON m.revision_id = r.id WHERE r.id = ?1",
                    [&session.plan_revision_id],
                    |row| row.get(0),
                )
                .optional()?;
            if source_version.is_none() {
                warnings.push(format!(
                    "训练「{}」（{}）缺少正式计划编号，已如实标记为未记录。",
                    session.plan_name, session.training_date
                ));
            }

            let mut content_hashes = BTreeSet::new();
            let mut occurrences = Vec::with_capacity(session.occurrences.len());
            for row in &session.occurrences {
                let pin = &row.frozen.exercise;
                content_hashes.insert(pin.content.sha256.clone());
                all_content_hashes.insert(pin.content.sha256.clone());
                exercise_keys.insert(pin.exercise_ref.key.clone());
                let mut image_paths = Vec::new();
                for asset in &pin.assets {
                    if !asset.is_usable() {
                        continue;
                    }
                    collect_frozen_asset(
                        &self.conn,
                        false,
                        &asset.sha256,
                        &asset.caption,
                        &pin.name,
                        &mut assets,
                        &mut missing_images,
                        &mut warnings,
                    )?;
                    image_paths.push(format!("assets/{}.png", asset.sha256));
                }
                occurrences.push(EvidenceOccurrence {
                    id: row.id.clone(),
                    position: row.position,
                    frozen: row.frozen.clone(),
                    result: row.result.clone(),
                    image_paths,
                });
            }

            let reviews = self.load_session_reviews(&content_hashes, &mut attachments)?;
            let retractions = session
                .events
                .iter()
                .filter(|event| event.kind == SessionEventKind::ResultRetracted)
                .map(exchange::decode_retraction)
                .collect::<Vec<_>>();
            let note_corrections = session
                .events
                .iter()
                .filter(|event| event.kind == SessionEventKind::NoteCorrected)
                .map(exchange::decode_note_correction)
                .collect::<Vec<_>>();
            let image_count = occurrences
                .iter()
                .map(|o| o.image_paths.len())
                .sum::<usize>();
            let missing_count = session
                .occurrences
                .iter()
                .flat_map(|o| &o.frozen.exercise.assets)
                .filter(|asset| {
                    assets
                        .get(&asset.sha256)
                        .is_none_or(|a| a.status != "available")
                })
                .map(|asset| &asset.sha256)
                .collect::<BTreeSet<_>>()
                .len();
            summaries.push(EvidenceSessionSummary {
                session_id: session.id.clone(),
                plan_name: session.plan_name.clone(),
                source_version: source_version.clone(),
                training_date: session.training_date.to_string(),
                status: session.status,
                occurrence_count: session.occurrences.len(),
                recorded_count: session
                    .occurrences
                    .iter()
                    .filter(|o| o.result.is_some())
                    .count(),
                feedback_submitted: session.feedback.is_some(),
                retraction_count: retractions.len(),
                correction_count: note_corrections.len(),
                review_count: reviews.len(),
                image_count,
                missing_image_count: missing_count,
                unreviewed_exercises: session.snapshot.unreviewed_exercises.clone(),
            });
            sessions.push(EvidenceSession {
                session_id: session.id.clone(),
                plan_revision_id: session.plan_revision_id.clone(),
                source_version,
                plan_name: session.plan_name.clone(),
                training_date: session.training_date.to_string(),
                status: session.status,
                version: session.version,
                started_at: session
                    .started_at
                    .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                paused_at: session
                    .paused_at
                    .map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)),
                ended_at: session
                    .ended_at
                    .map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)),
                abort_reason: session.abort_reason,
                abort_note: session.abort_note.clone(),
                unreviewed_exercises: session.snapshot.unreviewed_exercises.clone(),
                prescription: session.snapshot.prescription.clone(),
                occurrences,
                batches: session.batches.clone(),
                retractions,
                note_corrections,
                feedback: session.feedback.clone(),
                reviews,
                events: session.events.clone(),
            });
        }

        let asset_list: Vec<EvidenceAsset> = assets.into_values().collect();
        let mut attachment_list: Vec<EvidenceAttachment> = attachments.into_values().collect();
        for asset in &asset_list {
            if asset.status == "available" {
                entries.push(ZipEntry {
                    path: asset.path.clone(),
                    bytes: frozen_image(&self.conn, &asset.sha256)?,
                });
            }
        }
        for attachment in &mut attachment_list {
            let bytes: Option<Vec<u8>> = self
                .conn
                .query_row(
                    "SELECT bytes FROM library_review_attachment WHERE sha256 = ?1",
                    [&attachment.sha256],
                    |row| row.get(0),
                )
                .optional()?;
            match bytes {
                Some(bytes) if exchange::sha256_hex(&bytes) == attachment.sha256 => {
                    attachment.bytes = bytes.len();
                    entries.push(ZipEntry {
                        path: attachment.path.clone(),
                        bytes,
                    });
                }
                _ => warnings.push(format!(
                    "外部审核附件 {} 缺失或指纹校验失败，未随包附带原件。",
                    attachment.file_name
                )),
            }
        }

        let management_events = self.load_management_events(&all_content_hashes, &exercise_keys)?;
        let scope = EvidenceScope {
            kind: "training_sessions",
            session_count: sessions.len(),
            includes: vec![
                "frozen_prescription",
                "exercise_guidance",
                "actual_results_and_sets",
                "user_notes_verbatim",
                "note_corrections",
                "retractions",
                "next_day_feedback",
                "external_reviews_and_events",
                "frozen_images",
            ],
        };
        let mut files = Vec::new();
        let mut fingerprint_parts: Vec<Vec<u8>> = Vec::new();
        for session in &sessions {
            fingerprint_parts.push(serde_json::to_vec(&(&session.session_id, session.version))?);
        }
        let mut document = EvidenceDocument {
            schema: exchange::EVIDENCE_SCHEMA,
            schema_version: exchange::EXCHANGE_SCHEMA_VERSION,
            exported_at: now.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            app_version,
            root_id,
            scope,
            sessions,
            assets: asset_list,
            review_attachments: attachment_list,
            management_events,
            files: Vec::new(),
            warnings: warnings.clone(),
        };
        // `files` inside evidence.json covers binary payload entries; the
        // rendered evidence.json/evidence.md digests live in the IPC preview
        // and manifest.json since a file cannot embed its own digest.
        for entry in &entries {
            files.push(ExportedFile {
                path: entry.path.clone(),
                sha256: exchange::sha256_hex(&entry.bytes),
                bytes: entry.bytes.len(),
            });
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        document.files = files.clone();

        let json_text = serde_json::to_string_pretty(&document)?;
        let json_sha256 = exchange::sha256_hex(json_text.as_bytes());
        entries.push(ZipEntry {
            path: "evidence.json".to_owned(),
            bytes: json_text.as_bytes().to_vec(),
        });
        let markdown_text = exchange::render_evidence_markdown(&document);
        let markdown_sha256 = exchange::sha256_hex(markdown_text.as_bytes());
        entries.push(ZipEntry {
            path: "evidence.md".to_owned(),
            bytes: markdown_text.as_bytes().to_vec(),
        });
        files.push(ExportedFile {
            path: "evidence.json".to_owned(),
            sha256: json_sha256.clone(),
            bytes: json_text.len(),
        });
        files.push(ExportedFile {
            path: "evidence.md".to_owned(),
            sha256: markdown_sha256.clone(),
            bytes: markdown_text.len(),
        });
        files.sort_by(|a, b| a.path.cmp(&b.path));

        // Exclude wall-clock `exported_at` and rendered file digests from the
        // token so confirming a few seconds later still matches; any root,
        // session, review, management or asset fact change alters this input.
        let canonical_facts = serde_json::to_vec(&(
            &document.root_id,
            &fingerprint_parts,
            &document.scope,
            &document.sessions,
            &document.assets,
            &document.review_attachments,
            &document.management_events,
        ))?;
        let preview_token = exchange::content_token("evidence-export-v1", &[&canonical_facts]);
        let bundle_file_name = format!(
            "training-feedback-evidence-{}-{}sessions.zip",
            now.format("%Y%m%d"),
            summaries.len()
        );
        let total_occurrences = summaries.iter().map(|s| s.occurrence_count).sum();
        let image_bytes = document.assets.iter().map(|a| a.bytes).sum();

        Ok((
            EvidencePreview {
                session_ids: session_ids.to_vec(),
                summaries,
                total_occurrences,
                total_images: document
                    .assets
                    .iter()
                    .filter(|a| a.status == "available")
                    .count(),
                missing_images: missing_images.len(),
                image_bytes,
                attachment_count: document.review_attachments.len(),
                bundle_file_name,
                json_text,
                markdown_text,
                json_sha256,
                markdown_sha256,
                warnings,
                files,
                preview_token,
            },
            entries,
        ))
    }

    fn load_session_reviews(
        &self,
        content_hashes: &BTreeSet<String>,
        attachments: &mut BTreeMap<String, EvidenceAttachment>,
    ) -> StoreResult<Vec<EvidenceReview>> {
        let mut reviews = Vec::new();
        for hash in content_hashes {
            let mut stmt = self.conn.prepare(
                "SELECT r.id, r.content_sha256, r.conclusion, r.status, r.reviewer, r.occurred_at, \
                 r.confirmed_at, r.response_text, a.file_name, r.attachment_sha256, r.revoked_at, r.revoke_reason \
                 FROM library_review r LEFT JOIN library_review_attachment a ON a.sha256 = r.attachment_sha256 \
                 WHERE r.content_sha256 = ?1 ORDER BY r.created_at DESC, r.id DESC",
            )?;
            let records = stmt.query_map([hash], |row| {
                let status: String = row.get(3)?;
                Ok(crate::storage::library::ExerciseReviewRecord {
                    id: row.get(0)?,
                    exercise_ref: row.get(1)?,
                    conclusion: row.get(2)?,
                    status: match status.as_str() {
                        "approved" => crate::storage::library::ReviewStatus::Approved,
                        "insufficient_information" => {
                            crate::storage::library::ReviewStatus::InsufficientInformation
                        }
                        "rejected" => crate::storage::library::ReviewStatus::Rejected,
                        "revoked" => crate::storage::library::ReviewStatus::Revoked,
                        _ => return Err(rusqlite::Error::InvalidQuery),
                    },
                    reviewer: row.get(4)?,
                    occurred_at: row.get(5)?,
                    confirmed_at: row.get(6)?,
                    response_text: row.get(7)?,
                    attachment_name: row.get(8)?,
                    attachment_sha256: row.get(9)?,
                    revoked_at: row.get(10)?,
                    revoke_reason: row.get(11)?,
                })
            })?;
            for record in records {
                let record = record?;
                let mut events = self.conn.prepare(
                    "SELECT id, kind, occurred_at, note FROM library_review_event \
                     WHERE review_id = ?1 ORDER BY occurred_at, id",
                )?;
                let event_rows = events.query_map([&record.id], |row| {
                    Ok(EvidenceReviewEvent {
                        id: row.get(0)?,
                        kind: row.get(1)?,
                        occurred_at: row.get(2)?,
                        note: row.get(3)?,
                    })
                })?;
                let mut attachment_path = None;
                if let (Some(sha256), Some(file_name)) =
                    (&record.attachment_sha256, &record.attachment_name)
                {
                    let leaf = exchange::safe_leaf_name(file_name)
                        .unwrap_or_else(|| "attachment.bin".to_owned());
                    let path = format!("attachments/{sha256}-{leaf}");
                    attachment_path = Some(path.clone());
                    attachments
                        .entry(sha256.clone())
                        .or_insert_with(|| EvidenceAttachment {
                            sha256: sha256.clone(),
                            path,
                            file_name: file_name.clone(),
                            bytes: 0,
                            review_ids: Vec::new(),
                        })
                        .review_ids
                        .push(record.id.clone());
                }
                let event_rows = event_rows.collect::<Result<Vec<_>, _>>()?;
                reviews.push(EvidenceReview {
                    record,
                    attachment_path,
                    events: event_rows,
                });
            }
        }
        Ok(reviews)
    }

    fn load_management_events(
        &self,
        content_hashes: &BTreeSet<String>,
        exercise_keys: &BTreeSet<String>,
    ) -> StoreResult<Vec<crate::exchange::EvidenceManagementEvent>> {
        let mut events = BTreeMap::new();
        for key in exercise_keys {
            let mut stmt = self.conn.prepare(
                "SELECT id, occurred_at, action, exercise_key, exercise_ref, summary, details_json \
                 FROM library_audit_event WHERE exercise_key = ?1 ORDER BY occurred_at, id",
            )?;
            let rows = stmt.query_map([key], |row| {
                let details: String = row.get(6)?;
                Ok(crate::exchange::EvidenceManagementEvent {
                    id: row.get(0)?,
                    occurred_at: row.get(1)?,
                    source: "library_audit",
                    action: row.get(2)?,
                    exercise_key: row.get(3)?,
                    exercise_ref: row.get(4)?,
                    summary: row.get(5)?,
                    details: serde_json::from_str(&details)
                        .unwrap_or(serde_json::Value::String(details)),
                })
            })?;
            for event in rows {
                let event = event?;
                events.insert(event.id.clone(), event);
            }
        }
        for hash in content_hashes {
            let mut stmt = self.conn.prepare(
                "SELECT e.id, e.occurred_at, e.kind, e.note, e.impact_hash, r.id, r.action, r.status, r.reason, r.resolution_note \
                 FROM library_request_event e \
                 JOIN library_request r ON r.id = e.request_id \
                 JOIN library_request_target t ON t.request_id = r.id \
                 WHERE t.content_sha256 = ?1 ORDER BY e.occurred_at, e.id",
            )?;
            let rows = stmt.query_map([hash], |row| {
                let kind: String = row.get(2)?;
                let action: String = row.get(6)?;
                let reason: String = row.get(8)?;
                let note: String = row.get(3)?;
                Ok(crate::exchange::EvidenceManagementEvent {
                    id: row.get(0)?,
                    occurred_at: row.get(1)?,
                    source: "removal_restore_request",
                    action: format!("{action}:{kind}"),
                    exercise_key: None,
                    exercise_ref: Some(hash.clone()),
                    summary: format!("{action}：{reason}"),
                    details: serde_json::json!({
                        "requestId": row.get::<_, String>(5)?,
                        "status": row.get::<_, String>(7)?,
                        "reason": reason,
                        "note": note,
                        "resolutionNote": row.get::<_, String>(9)?,
                        "impactHash": row.get::<_, String>(4)?,
                    }),
                })
            })?;
            for event in rows {
                let event = event?;
                events.insert(event.id.clone(), event);
            }
        }
        let mut list: Vec<_> = events.into_values().collect();
        list.sort_by(|a, b| {
            a.occurred_at
                .cmp(&b.occurred_at)
                .then_with(|| a.id.cmp(&b.id))
        });
        Ok(list)
    }
}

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
                    bytes: bytes.len(),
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

fn prescription_pins(prescription: &Prescription) -> Vec<&ExercisePin> {
    let mut pins = Vec::new();
    for item in &prescription.items {
        match item {
            PlanItem::Action(action) => pins.push(&action.exercise),
            PlanItem::Group(group) => {
                for member in &group.members {
                    pins.push(&member.exercise);
                }
            }
        }
    }
    pins
}

fn raw_dose(dose: &crate::prescription::Dose) -> RawDose {
    RawDose {
        id: Some(format!("set-{}", dose.order)),
        order: Some(dose.order),
        value: dose.value.map(exchange::format_number).unwrap_or_default(),
        note: dose.note.clone(),
        rest_after_seconds: exchange::format_number(dose.rest_after_seconds),
    }
}

fn raw_mode(mode: Mode) -> (ExecutionMode, bool, Option<crate::prescription::Start>) {
    match mode {
        Mode::Whole => (ExecutionMode::Whole, false, None),
        Mode::SeparateSides => (ExecutionMode::SeparateSides, true, None),
        Mode::Alternating { per_side, start } => {
            (ExecutionMode::Alternating, per_side, Some(start))
        }
    }
}

/// Converts a normalized prescription back into the standalone draft shape so
/// exported `plan.json` round-trips through `Store::import_plan_draft`.
fn prescription_to_raw(prescription: &Prescription) -> RawPlanDraft {
    let items = prescription
        .items
        .iter()
        .map(|item| match item {
            PlanItem::Action(action) => {
                let (mode, per_side, start) = raw_mode(action.mode);
                RawPlanItem::Action(RawAction {
                    id: action.id.clone(),
                    exercise_ref: Some(action.exercise.content.sha256.clone()),
                    exercise_name: action.exercise.name.clone(),
                    phase: Some(action.phase),
                    mode: Some(mode),
                    per_side,
                    start,
                    unit: Some(action.unit),
                    first_side: action.first_side,
                    rest_between_sides_seconds: exchange::format_number(
                        action.rest_between_sides_seconds,
                    ),
                    rest_after_seconds: exchange::format_number(action.rest_after_seconds),
                    note: action.note.clone(),
                    sets: action.sets.iter().map(raw_dose).collect(),
                })
            }
            PlanItem::Group(group) => {
                let members = group
                    .members
                    .iter()
                    .map(|member| {
                        let (mode, per_side, start) = raw_mode(member.mode);
                        RawMember {
                            id: member.id.clone(),
                            exercise_ref: Some(member.exercise.content.sha256.clone()),
                            exercise_name: member.exercise.name.clone(),
                            mode: Some(mode),
                            per_side,
                            start,
                            unit: Some(member.unit),
                            rest_after_seconds: exchange::format_number(member.rest_after_seconds),
                            note: member.note.clone(),
                            sets: member.sets.iter().map(raw_dose).collect(),
                        }
                    })
                    .collect();
                RawPlanItem::Group(RawGroup {
                    id: group.id.clone(),
                    name: group.name.clone(),
                    phase: Some(group.phase),
                    round_count: group.round_count.to_string(),
                    side_sequence: Some(group.side_sequence),
                    first_side: group.first_side,
                    transition: group.transition.clone(),
                    rest_between_sides_seconds: exchange::format_number(
                        group.rest_between_sides_seconds,
                    ),
                    rest_between_rounds_seconds: exchange::format_number(
                        group.rest_between_rounds_seconds,
                    ),
                    rest_after_seconds: exchange::format_number(group.rest_after_seconds),
                    note: group.note.clone(),
                    members,
                })
            }
        })
        .collect();
    RawPlanDraft {
        format_version: 1,
        name: prescription.name.clone(),
        purpose: prescription.purpose.clone(),
        rationale: prescription.rationale.clone(),
        items,
    }
}
