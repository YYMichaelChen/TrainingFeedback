use super::*;

impl Store {
    pub fn create_plan(
        &self,
        draft: &RawPlanDraft,
        now: DateTime<Utc>,
    ) -> StoreResult<PlanEditorData> {
        let tx = self.begin_immediate()?;
        let plan_id = Uuid::new_v4().to_string();
        let revision_id = Uuid::new_v4().to_string();
        insert_new_plan_rows(
            &tx,
            &plan_id,
            &revision_id,
            DraftKind::New,
            None,
            None,
            &draft,
            now,
        )?;
        let record = load_revision(&tx, &revision_id)?;
        let data = build_editor_data(&tx, &record)?;
        tx.commit()?;
        Ok(data)
    }

    /// Persists the raw editing document verbatim, even when incomplete or invalid,
    /// and refreshes the normalized prescription only when the draft compiles cleanly.
    pub fn save_plan(
        &self,
        revision_id: &str,
        expected_edit_version: u64,
        draft: &RawPlanDraft,
        now: DateTime<Utc>,
    ) -> StoreResult<PlanEditorData> {
        if draft.items.len() > crate::prescription::MAX_PLAN_ITEMS {
            return Err(StoreError::Domain(
                "计划中的动作和动作组数量超过上限，请拆分计划。",
            ));
        }
        let tx = self.begin_immediate()?;
        let record = load_revision(&tx, revision_id)?;
        if record.status != crate::plan_draft::PlanRevisionStatus::Draft
            || record.edit_version != expected_edit_version
        {
            return Err(StoreError::StaleTarget);
        }
        let (prescription, mut issues) = compile_draft(&tx, draft, true)?;
        let is_complete = prescription.is_some();
        let kind = record.draft_kind.unwrap_or(DraftKind::New);
        match kind {
            DraftKind::New | DraftKind::Copy if is_complete => {
                let base = match record.meta {
                    Some(meta) => meta.base_number,
                    None => allocate_base_number(&tx, record.requested_base_number)?,
                };
                upsert_meta(&tx, revision_id, &record.plan_id, base, 1, 0, now)?;
            }
            DraftKind::Upgrade if is_complete => {
                let source = load_active_revision(&tx, &record.plan_id)?;
                match (source, record.source_revision_id.as_deref()) {
                    (Some(source), Some(source_id)) if source.id == source_id => {
                        let before = parse_prescription(&source)?;
                        let changes =
                            diff_prescriptions(Some(&before), prescription.as_ref().unwrap());
                        if let Some(meta) = source.meta {
                            if let Some((s, d)) =
                                next_upgrade_parts(meta.structural, meta.dose, &changes)
                            {
                                upsert_meta(
                                    &tx,
                                    revision_id,
                                    &record.plan_id,
                                    meta.base_number,
                                    s,
                                    d,
                                    now,
                                )?;
                            } else {
                                tx.execute(
                                    "DELETE FROM plan_revision_meta WHERE revision_id = ?1",
                                    [revision_id],
                                )?;
                                issues.push(PlanIssue::warning(
                                    "NO_CHANGES",
                                    "plan",
                                    None,
                                    None,
                                    "当前升级草稿与启用版本没有差异；仅修改变更理由不构成升级。",
                                ));
                            }
                        }
                    }
                    _ => {
                        tx.execute(
                            "DELETE FROM plan_revision_meta WHERE revision_id = ?1",
                            [revision_id],
                        )?;
                        issues.push(PlanIssue::error(
                            "SOURCE_SUPERSEDED",
                            "plan",
                            None,
                            None,
                            "源版本已不再是当前启用版本，请重新基于最新启用版创建升级。",
                        ));
                    }
                }
            }
            DraftKind::Upgrade => {
                tx.execute(
                    "DELETE FROM plan_revision_meta WHERE revision_id = ?1",
                    [revision_id],
                )?;
            }
            _ => {}
        }
        let (prescription_json, occurrences_json, occurrence_count) = match &prescription {
            Some(p) => {
                let expanded = p.expand()?;
                let count = expanded.len();
                (
                    serde_json::to_string(p)?,
                    serde_json::to_string(&expanded)?,
                    count,
                )
            }
            None => ("{}".to_owned(), "[]".to_owned(), 0),
        };
        let issue_count = issues
            .iter()
            .filter(|i| i.severity == IssueSeverity::Error)
            .count();
        let affected = tx.execute(
            "UPDATE training_plan_revision \
             SET name = ?1, prescription_json = ?2, occurrences_json = ?3, edit_version = edit_version + 1 \
             WHERE id = ?4 AND status = 'draft' AND edit_version = ?5",
            params![draft.name, prescription_json, occurrences_json, revision_id, expected_edit_version as i64],
        )?;
        if affected != 1 {
            return Err(StoreError::StaleTarget);
        }
        tx.execute(
            "UPDATE plan_draft \
             SET format_version = ?1, document_json = ?2, is_complete = ?3, issue_count = ?4, occurrence_count = ?5, updated_at = ?6 \
             WHERE revision_id = ?7",
            params![
                draft.format_version,
                serde_json::to_string(draft)?,
                is_complete as i64,
                issue_count as i64,
                occurrence_count as i64,
                format_ts(now),
                revision_id,
            ],
        )?;
        tx.execute(
            "UPDATE training_plan SET updated_at = ?1 WHERE id = ?2",
            params![format_ts(now), record.plan_id],
        )?;
        let updated = load_revision(&tx, revision_id)?;
        let data = build_editor_data(&tx, &updated)?;
        tx.commit()?;
        Ok(data)
    }
    /// Copies any revision into an independent new plan with a unique name and fresh node IDs.
    pub fn copy_plan(&self, revision_id: &str, now: DateTime<Utc>) -> StoreResult<PlanEditorData> {
        let tx = self.begin_immediate()?;
        let source = load_revision(&tx, revision_id)?;
        let mut draft = match &source.document_json {
            Some(json) => serde_json::from_str(json)?,
            None => raw_from_prescription(&parse_prescription(&source)?),
        };
        regenerate_ids(&mut draft);
        draft.name = unique_copy_name(&tx, &draft.name)?;
        draft.rationale = String::new();
        let plan_id = Uuid::new_v4().to_string();
        let new_revision_id = Uuid::new_v4().to_string();
        insert_new_plan_rows(
            &tx,
            &plan_id,
            &new_revision_id,
            DraftKind::Copy,
            None,
            None,
            &draft,
            now,
        )?;
        let record = load_revision(&tx, &new_revision_id)?;
        let data = build_editor_data(&tx, &record)?;
        tx.commit()?;
        Ok(data)
    }

    /// Creates an upgrade draft from the plan's latest active revision, or returns the
    /// existing draft so editing continues without creating a second draft.
    pub fn upgrade_plan(&self, plan_id: &str, now: DateTime<Utc>) -> StoreResult<PlanEditorData> {
        if is_builtin_plan_id(plan_id) {
            return Err(StoreError::Domain(
                "内置计划不能直接升级，请先复制为独立草稿。",
            ));
        }
        let tx = self.begin_immediate()?;
        let existing: Option<String> = tx
            .query_row(
                "SELECT id FROM training_plan_revision WHERE plan_id = ?1 AND status = 'draft'",
                [plan_id],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(revision_id) = existing {
            let record = load_revision(&tx, &revision_id)?;
            let data = build_editor_data(&tx, &record)?;
            tx.commit()?;
            return Ok(data);
        }
        let source = load_active_revision(&tx, plan_id)?
            .ok_or(StoreError::Domain("该计划还没有已启用版本，无法修改计划。"))?;
        let prescription = parse_prescription(&source)?;
        let draft = raw_from_prescription(&prescription);
        let revision_id = Uuid::new_v4().to_string();
        let next_number: i64 = tx.query_row(
            "SELECT COALESCE(MAX(revision_number), 0) + 1 FROM training_plan_revision WHERE plan_id = ?1",
            [plan_id],
            |row| row.get(0),
        )?;
        let timestamp = format_ts(now);
        tx.execute(
            "INSERT INTO training_plan_revision \
             (id, plan_id, revision_number, status, name, prescription_json, occurrences_json, edit_version, created_at) \
             VALUES (?1, ?2, ?3, 'draft', ?4, ?5, ?6, 1, ?7)",
            params![
                revision_id,
                plan_id,
                next_number,
                prescription.name,
                source.prescription_json,
                source.occurrences_json,
                timestamp,
            ],
        )?;
        tx.execute(
            "INSERT INTO plan_draft (revision_id, kind, source_revision_id, format_version, document_json, is_complete, occurrence_count, created_at, updated_at) \
             VALUES (?1, 'upgrade', ?2, ?3, ?4, 1, ?5, ?6, ?6)",
            params![
                revision_id,
                source.id,
                DRAFT_FORMAT_VERSION,
                serde_json::to_string(&draft)?,
                source.occurrence_count as i64,
                timestamp,
            ],
        )?;
        tx.execute(
            "UPDATE training_plan SET updated_at = ?1 WHERE id = ?2",
            params![timestamp, plan_id],
        )?;
        let record = load_revision(&tx, &revision_id)?;
        let data = build_editor_data(&tx, &record)?;
        tx.commit()?;
        Ok(data)
    }

    pub fn discard_plan(&self, revision_id: &str, expected_edit_version: u64) -> StoreResult<()> {
        let tx = self.begin_immediate()?;
        let record = load_revision(&tx, revision_id)?;
        if record.status != crate::plan_draft::PlanRevisionStatus::Draft
            || record.edit_version != expected_edit_version
        {
            return Err(StoreError::StaleTarget);
        }
        let referenced: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM training_session WHERE plan_revision_id = ?1) OR EXISTS(SELECT 1 FROM plan_draft WHERE revision_id = ?1 AND original_bytes IS NOT NULL)",
            [revision_id],
            |row| row.get(0),
        )?;
        if referenced {
            return Err(StoreError::Domain(
                "该计划已被引用或保留导入原件，不能删除。",
            ));
        }
        tx.execute(
            "DELETE FROM plan_draft WHERE revision_id = ?1",
            [revision_id],
        )?;
        tx.execute(
            "DELETE FROM plan_revision_meta WHERE revision_id = ?1",
            [revision_id],
        )?;
        tx.execute(
            "DELETE FROM training_plan_revision WHERE id = ?1 AND status = 'draft'",
            [revision_id],
        )?;
        let remaining: i64 = tx.query_row(
            "SELECT count(*) FROM training_plan_revision WHERE plan_id = ?1",
            [&record.plan_id],
            |row| row.get(0),
        )?;
        if remaining == 0 {
            tx.execute("DELETE FROM training_plan WHERE id = ?1", [&record.plan_id])?;
        }
        tx.commit()?;
        Ok(())
    }
}
