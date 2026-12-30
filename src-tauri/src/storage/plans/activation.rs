use super::*;

impl Store {
    /// Read-only preview of the saved draft (or an optional unsaved in-memory draft).
    pub fn preview_plan(
        &self,
        revision_id: &str,
        expected_edit_version: u64,
        draft: Option<&RawPlanDraft>,
    ) -> StoreResult<PlanPreview> {
        let record = load_revision(&self.conn, revision_id)?;
        if record.status != crate::plan_draft::PlanRevisionStatus::Draft
            || record.edit_version != expected_edit_version
        {
            return Err(StoreError::StaleTarget);
        }
        let owned;
        let draft = match draft {
            Some(draft) => draft,
            None => {
                owned = serde_json::from_str(
                    record
                        .document_json
                        .as_deref()
                        .ok_or(StoreError::Domain("草稿缺少可编辑文档，请重新保存。"))?,
                )?;
                &owned
            }
        };
        evaluate_draft(&self.conn, &record, draft).map(|(preview, _, _)| preview)
    }

    /// Re-compiles the latest saved draft, verifies the preview token and source active
    /// revision, freezes every referenced exercise pin, and atomically replaces the active revision.
    pub fn activate_plan(
        &self,
        revision_id: &str,
        expected_edit_version: u64,
        expected_preview_token: &str,
        now: DateTime<Utc>,
    ) -> StoreResult<PlanListItem> {
        let tx = self.begin_immediate()?;
        let record = load_revision(&tx, revision_id)?;
        if record.status != crate::plan_draft::PlanRevisionStatus::Draft
            || record.edit_version != expected_edit_version
        {
            return Err(StoreError::StaleTarget);
        }
        let draft: RawPlanDraft = serde_json::from_str(
            record
                .document_json
                .as_deref()
                .ok_or(StoreError::Domain("草稿缺少可编辑文档，请重新保存。"))?,
        )?;
        let (preview, prescription, _) = evaluate_draft(&tx, &record, &draft)?;
        if preview.preview_token != expected_preview_token {
            return Err(StoreError::StaleTarget);
        }
        if !preview.can_activate {
            return Err(StoreError::Domain(
                "草稿尚未完善或与启用版本无差异，请根据问题清单修正后再启用。",
            ));
        }
        let mut prescription =
            prescription.ok_or(StoreError::Domain("草稿尚未形成有效处方，无法启用。"))?;
        for item in &mut prescription.items {
            match item {
                PlanItem::Action(action) => {
                    action.exercise = eligible_pin(&tx, &action.exercise.content.sha256, true)?;
                }
                PlanItem::Group(group) => {
                    for member in &mut group.members {
                        member.exercise = eligible_pin(&tx, &member.exercise.content.sha256, true)?;
                    }
                }
            }
        }
        prescription.validate_for_activation()?;
        let occurrences = prescription.expand()?;
        if occurrences.is_empty() {
            return Err(StoreError::Domain("计划至少需要一个可执行动作才能启用。"));
        }
        if record.draft_kind != Some(DraftKind::Upgrade) && record.meta.is_none() {
            let base = allocate_base_number(&tx, record.requested_base_number)?;
            upsert_meta(&tx, revision_id, &record.plan_id, base, 1, 0, now)?;
        }
        let timestamp = format_ts(now);
        tx.execute(
            "UPDATE training_plan_revision SET status = 'superseded' WHERE plan_id = ?1 AND status = 'active'",
            [&record.plan_id],
        )?;
        let affected = tx.execute(
            "UPDATE training_plan_revision \
             SET status = 'active', name = ?1, prescription_json = ?2, occurrences_json = ?3, activated_at = ?4 \
             WHERE id = ?5 AND status = 'draft' AND edit_version = ?6",
            params![
                prescription.name,
                serde_json::to_string(&prescription)?,
                serde_json::to_string(&occurrences)?,
                timestamp,
                revision_id,
                expected_edit_version as i64,
            ],
        )?;
        if affected != 1 {
            return Err(StoreError::StaleTarget);
        }
        tx.execute(
            "UPDATE plan_draft SET is_complete = 1, issue_count = 0, occurrence_count = ?1, updated_at = ?2 WHERE revision_id = ?3",
            params![occurrences.len() as i64, timestamp, revision_id],
        )?;
        tx.execute(
            "UPDATE training_plan SET updated_at = ?1 WHERE id = ?2",
            params![timestamp, record.plan_id],
        )?;
        let activated = load_revision(&tx, revision_id)?;
        let summary = to_list_item(&activated, None);
        tx.commit()?;
        Ok(summary)
    }
}
