use super::*;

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
    ) -> StoreResult<Vec<ZipEntry>> {
        let (preview, mut entries) = self.build_plan_payload(revision_id, intent, now)?;
        if preview.preview_token != expected_token {
            return Err(StoreError::StaleTarget);
        }
        entries.push(manifest_entry(&preview.files, now)?);
        exchange::zip_size(&entries)?;
        Ok(entries)
    }

    pub fn plan_template(&self) -> StoreResult<PlanTemplate> {
        let envelope = exchange::plan_template();
        let warnings = ["示例动作未绑定动作库版本，请补全 JSON 后再导入。".to_owned()];
        Ok(PlanTemplate {
            json_text: serde_json::to_string_pretty(&envelope)?,
            markdown_text: exchange::render_plan_markdown(
                &envelope,
                None,
                None,
                None,
                &[],
                &warnings,
            ),
        })
    }

    fn build_plan_payload(
        &self,
        revision_id: &str,
        intent: PlanExportIntent,
        now: DateTime<Utc>,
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
        let mut entries = Vec::new();
        let draft = data.status == crate::plan_draft::PlanRevisionStatus::Draft;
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
                        &mut entries,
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

        entries.extend([
            ZipEntry {
                path: "plan.json".to_owned(),
                bytes: json_text.as_bytes().to_vec(),
            },
            ZipEntry {
                path: "plan.md".to_owned(),
                bytes: markdown_text.as_bytes().to_vec(),
            },
        ]);
        if let Some((name, bytes)) = &original {
            entries.push(ZipEntry {
                path: format!("original/{name}"),
                bytes: bytes.to_vec(),
            });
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
        entries.push(manifest_entry(&files, now)?);
        exchange::zip_size(&entries)?;
        entries.pop();
        Ok((
            PlanExportPreview {
                revision_id: data.revision_id,
                plan_id: data.plan_id,
                intent,
                status: data.status,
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
