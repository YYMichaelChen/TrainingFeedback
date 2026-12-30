use super::*;

impl Store {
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
    ) -> StoreResult<Vec<ZipEntry>> {
        let (preview, mut entries) = self.build_evidence_payload(session_ids, now)?;
        if preview.preview_token != expected_token {
            return Err(StoreError::StaleTarget);
        }
        entries.push(manifest_entry(&preview.files, now)?);
        exchange::zip_size(&entries)?;
        Ok(entries)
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
                        &mut entries,
                        &mut warnings,
                    )?;
                    if let Some(image) = assets
                        .get(&asset.sha256)
                        .filter(|a| a.status == "available")
                    {
                        image_paths.push(image.path.clone());
                    }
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
                .flat_map(|o| &o.image_paths)
                .collect::<BTreeSet<_>>()
                .len();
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
                    exchange::zip_size(&entries)?;
                }
                _ => warnings.push(format!(
                    "外部审核附件 {} 缺失或指纹校验失败，未随包附带原件。",
                    attachment.file_name
                )),
            }
        }

        attachment_list.retain(|item| item.bytes > 0);
        let available: BTreeSet<_> = attachment_list.iter().map(|a| a.path.as_str()).collect();
        for review in sessions.iter_mut().flat_map(|s| &mut s.reviews) {
            if review
                .attachment_path
                .as_deref()
                .is_some_and(|path| !available.contains(path))
            {
                review.attachment_path = None;
            }
            if review.record.attachment_sha256.is_some() && review.record.attachment_name.is_none()
            {
                warnings.push("审核附件缺失，未随包附带原件。".to_owned());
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
        let total_occurrences = summaries.iter().map(|s| s.occurrence_count).sum();
        let image_bytes = document
            .assets
            .iter()
            .filter(|a| a.status == "available")
            .map(|a| a.bytes)
            .sum();

        entries.push(manifest_entry(&files, now)?);
        exchange::zip_size(&entries)?;
        entries.pop();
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
                Ok(crate::review_record::ExerciseReviewRecord {
                    id: row.get(0)?,
                    exercise_ref: row.get(1)?,
                    conclusion: row.get(2)?,
                    status: match status.as_str() {
                        "approved" => crate::review_record::ReviewStatus::Approved,
                        "insufficient_information" => {
                            crate::review_record::ReviewStatus::InsufficientInformation
                        }
                        "rejected" => crate::review_record::ReviewStatus::Rejected,
                        "revoked" => crate::review_record::ReviewStatus::Revoked,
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
                    let attachment =
                        attachments
                            .entry(sha256.clone())
                            .or_insert_with(|| EvidenceAttachment {
                                sha256: sha256.clone(),
                                path,
                                file_name: file_name.clone(),
                                bytes: 0,
                                review_ids: Vec::new(),
                            });
                    if !attachment.review_ids.contains(&record.id) {
                        attachment.review_ids.push(record.id.clone());
                    }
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
