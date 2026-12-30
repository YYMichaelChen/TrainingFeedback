use super::*;

fn canonical_builtin_active(conn: &Connection, plan_id: &str) -> StoreResult<Option<String>> {
    conn.query_row(
        "SELECT id FROM training_plan_revision WHERE plan_id = ?1 AND status = 'active'",
        [plan_id],
        |row| row.get(0),
    )
    .optional()
    .map_err(StoreError::from)
}

// Compare immutable import identities, never names or the user's edited draft.
fn original_item_ids(bytes: &[u8]) -> Vec<String> {
    #[derive(Deserialize)]
    struct OriginalEnvelope {
        plan: OriginalBody,
    }
    #[derive(Deserialize)]
    struct OriginalBody {
        items: Vec<OriginalItem>,
    }
    #[derive(Deserialize)]
    struct OriginalItem {
        id: String,
    }
    let mut ids = serde_json::from_slice::<OriginalEnvelope>(bytes)
        .map(|envelope| {
            envelope
                .plan
                .items
                .into_iter()
                .map(|item| item.id)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    ids.sort();
    ids
}

fn legacy_builtin_active_exists(
    conn: &Connection,
    template: &BuiltinTemplate,
) -> StoreResult<bool> {
    let mut stmt = conn.prepare(
        "SELECT d.original_sha256, d.original_bytes \
         FROM plan_draft d \
         JOIN training_plan_revision r ON r.id = d.revision_id \
         WHERE r.status IN ('active', 'draft') \
           AND d.original_bytes IS NOT NULL \
           AND r.plan_id NOT IN (?1, ?2)",
    )?;
    let mut rows = stmt.query(params![
        BUILTIN_PLAN_SPECS[0].plan_id,
        BUILTIN_PLAN_SPECS[1].plan_id
    ])?;
    while let Some(row) = rows.next()? {
        if row.get_ref(0)?.as_str().ok() == Some(template.sha256.as_str())
            || original_item_ids(
                row.get_ref(1)?
                    .as_blob()
                    .map_err(|_| StoreError::Domain("计划原件格式错误。"))?,
            ) == template.item_ids
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn install_builtin_plan(
    tx: &Transaction<'_>,
    spec: &BuiltinPlanSpec,
    template: &BuiltinTemplate,
    now: DateTime<Utc>,
) -> StoreResult<()> {
    let (prescription, issues) = compile_draft(tx, &template.draft, true)?;
    let mut prescription = prescription
        .filter(|_| !issues.iter().any(|i| i.severity == IssueSeverity::Error))
        .ok_or(StoreError::Domain("内置计划处方校验未通过，无法启用。"))?;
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
        return Err(StoreError::Domain("内置计划没有可执行动作，无法启用。"));
    }

    let plan_exists: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM training_plan WHERE id = ?1)",
        [spec.plan_id],
        |row| row.get(0),
    )?;
    let timestamp = format_ts(now);
    let base = if plan_exists {
        let existing_base: Option<u32> = tx
            .query_row(
                "SELECT base_number FROM plan_number WHERE plan_id = ?1",
                [spec.plan_id],
                |row| row.get(0),
            )
            .optional()?;
        match existing_base {
            Some(base) => base,
            None => allocate_base_number(&tx, None)?,
        }
    } else {
        tx.execute(
            "INSERT INTO training_plan (id, created_at, updated_at) VALUES (?1, ?2, ?2)",
            params![spec.plan_id, timestamp],
        )?;
        allocate_base_number(&tx, None)?
    };
    let structural: u32 = tx.query_row(
        "SELECT COALESCE(MAX(structural), 0) + 1 FROM plan_revision_meta WHERE base_number = ?1",
        [base],
        |row| row.get(0),
    )?;
    let next_number: i64 = tx.query_row(
        "SELECT COALESCE(MAX(revision_number), 0) + 1 FROM training_plan_revision WHERE plan_id = ?1",
        [spec.plan_id],
        |row| row.get(0),
    )?;
    let revision_id = Uuid::new_v4().to_string();
    let prescription_json = serde_json::to_string(&prescription)?;
    let occurrences_json = serde_json::to_string(&occurrences)?;
    tx.execute(
        "INSERT INTO training_plan_revision \
         (id, plan_id, revision_number, status, name, prescription_json, occurrences_json, edit_version, created_at, activated_at) \
         VALUES (?1, ?2, ?3, 'active', ?4, ?5, ?6, 1, ?7, ?7)",
        params![
            revision_id,
            spec.plan_id,
            next_number,
            prescription.name,
            prescription_json,
            occurrences_json,
            timestamp,
        ],
    )?;
    tx.execute(
        "INSERT INTO plan_draft \
         (revision_id, kind, format_version, document_json, is_complete, issue_count, occurrence_count, created_at, updated_at) \
         VALUES (?1, 'new', ?2, ?3, 1, 0, ?4, ?5, ?5)",
        params![
            revision_id,
            template.draft.format_version,
            serde_json::to_string(&template.draft)?,
            occurrences.len() as i64,
            timestamp,
        ],
    )?;
    upsert_meta(&tx, &revision_id, spec.plan_id, base, structural, 0, now)?;
    tx.execute(
        "UPDATE training_plan SET updated_at = ?1 WHERE id = ?2",
        params![timestamp, spec.plan_id],
    )?;
    Ok(())
}

impl Store {
    /// Installs missing built-in Pilates plans once per root. A canonical plan row left
    /// behind with only superseded revisions is a removal tombstone and is never revived
    /// automatically. Number exhaustion or legacy duplicates never block plan listing.
    pub fn ensure_builtin_plans(&mut self) -> StoreResult<()> {
        let mut missing = Vec::new();
        for (index, spec) in BUILTIN_PLAN_SPECS.iter().enumerate() {
            let exists: bool = self.conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM training_plan WHERE id = ?1)",
                [spec.plan_id],
                |row| row.get(0),
            )?;
            if !exists {
                missing.push((index, spec));
            }
        }
        if missing.is_empty() {
            return Ok(());
        }
        let tx = self.begin_immediate()?;
        let templates = builtin_templates()?;
        let now = Utc::now();
        for (index, spec) in missing {
            let still_missing: bool = tx.query_row(
                "SELECT NOT EXISTS(SELECT 1 FROM training_plan WHERE id = ?1)",
                [spec.plan_id],
                |row| row.get(0),
            )?;
            if !still_missing || legacy_builtin_active_exists(&tx, &templates[index])? {
                continue;
            }
            let next_base: i64 = tx.query_row(
                "SELECT COALESCE(MAX(base_number), 0) + 1 FROM plan_number",
                [],
                |row| row.get(0),
            )?;
            if next_base > 999 {
                continue;
            }
            install_builtin_plan(&tx, spec, &templates[index], now)?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn builtin_plans(&self) -> StoreResult<Vec<BuiltinPlan>> {
        let templates = builtin_templates()?;
        let mut result = Vec::with_capacity(BUILTIN_PLAN_SPECS.len());
        for (index, spec) in BUILTIN_PLAN_SPECS.iter().enumerate() {
            let active_id = canonical_builtin_active(&self.conn, spec.plan_id)?;
            let (revision_id, added) = match active_id {
                Some(revision_id) => (Some(revision_id), true),
                None => {
                    let legacy = legacy_builtin_active_exists(&self.conn, &templates[index])?;
                    (None, legacy)
                }
            };
            result.push(BuiltinPlan {
                key: spec.key.to_owned(),
                name: templates[index].draft.name.clone(),
                revision_id,
                added,
            });
        }
        Ok(result)
    }

    pub fn set_builtin_plan(&mut self, key: &str, revision_id: Option<&str>) -> StoreResult<()> {
        let (index, spec) = BUILTIN_PLAN_SPECS
            .iter()
            .enumerate()
            .find(|(_, spec)| spec.key == key)
            .ok_or(StoreError::Domain("未知的内置计划。"))?;
        let tx = self.begin_immediate()?;
        let now = Utc::now();
        match revision_id {
            Some(revision_id) => {
                let changed = tx.execute(
                    "UPDATE training_plan_revision SET status = 'superseded' \
                     WHERE id = ?1 AND plan_id = ?2 AND status = 'active'",
                    params![revision_id, spec.plan_id],
                )?;
                if changed != 1 {
                    return Err(StoreError::StaleTarget);
                }
                tx.execute(
                    "UPDATE training_plan SET updated_at = ?1 WHERE id = ?2",
                    params![format_ts(now), spec.plan_id],
                )?;
            }
            None => {
                let templates = builtin_templates()?;
                let template = &templates[index];
                if canonical_builtin_active(&tx, spec.plan_id)?.is_none()
                    && !legacy_builtin_active_exists(&tx, template)?
                {
                    install_builtin_plan(&tx, spec, template, now)?;
                }
            }
        }
        tx.commit()?;
        Ok(())
    }
}
