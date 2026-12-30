use super::{
    LIST_SELECT, PlanEditorData, PlanListItem, Store, StoreError, StoreResult, build_editor_data,
    load_revision, summary_row,
};

impl Store {
    /// Lightweight home cards: expanded step count and body areas extracted by SQLite JSON
    /// functions, never reading occurrences_json into Rust or deserializing guidance pins.
    pub fn home_plan_summaries(&self) -> StoreResult<Vec<(String, String, usize, Vec<String>)>> {
        let mut stmt = self.conn.prepare(
            "SELECT r.id, r.name, \
                    (SELECT COUNT(*) FROM json_each(r.occurrences_json)) AS step_count \
             FROM training_plan_revision r \
             WHERE r.status = 'active' \
             ORDER BY r.activated_at DESC, r.name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)? as usize,
            ))
        })?;
        let mut summaries = Vec::new();
        for row in rows {
            summaries.push(row?);
        }

        let mut area_stmt = self.conn.prepare(
            "SELECT r.id, area.value \
             FROM training_plan_revision r \
             JOIN json_each(r.occurrences_json) AS step \
             JOIN json_each(json_extract(step.value, '$.exercise.bodyAreas')) AS area \
             WHERE r.status = 'active' \
               AND typeof(area.value) = 'text' \
               AND trim(area.value) <> '' \
             ORDER BY r.id, CAST(step.key AS INTEGER), CAST(area.key AS INTEGER)",
        )?;
        let area_rows = area_stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut areas_by_id = std::collections::HashMap::<String, Vec<String>>::new();
        for row in area_rows {
            let (id, area) = row?;
            let entry = areas_by_id.entry(id).or_default();
            if !entry.iter().any(|existing| existing == &area) {
                entry.push(area);
            }
        }

        Ok(summaries
            .into_iter()
            .map(|(id, name, step_count)| {
                let areas = areas_by_id.remove(&id).unwrap_or_default();
                (id, name, step_count, areas)
            })
            .collect())
    }

    /// Active revisions for the training home selector: (revision_id, name, public_version).
    pub fn active_plans(&self) -> StoreResult<Vec<(String, String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT r.id, r.name, m.public_version \
             FROM training_plan_revision r \
             JOIN plan_revision_meta m ON m.revision_id = r.id \
             WHERE r.status = 'active' \
             ORDER BY r.activated_at DESC, r.name",
        )?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StoreError::from)
    }

    /// One row per plan: the pending draft when present (never duplicated with the old
    /// active snapshot), otherwise the active revision.
    pub fn list_plans(&self) -> StoreResult<Vec<PlanListItem>> {
        let mut stmt = self.conn.prepare(&format!("{LIST_SELECT}
            WHERE r.status='draft' OR (r.status='active' AND NOT EXISTS (
                SELECT 1 FROM training_plan_revision pending WHERE pending.plan_id=r.plan_id AND pending.status='draft'))
            ORDER BY COALESCE(d.updated_at, p.updated_at) DESC, r.name"))?;
        Ok(stmt.query_map([], summary_row)?.collect::<Result<_, _>>()?)
    }

    pub fn list_plan_revisions(&self, plan_id: &str) -> StoreResult<Vec<PlanListItem>> {
        let mut stmt = self.conn.prepare(&format!(
            "{LIST_SELECT} WHERE r.plan_id=?1 ORDER BY r.revision_number DESC"
        ))?;
        Ok(stmt
            .query_map([plan_id], summary_row)?
            .collect::<Result<_, _>>()?)
    }

    pub fn get_plan(&self, revision_id: &str) -> StoreResult<PlanEditorData> {
        let record = load_revision(&self.conn, revision_id)?;
        build_editor_data(&self.conn, &record)
    }
}
