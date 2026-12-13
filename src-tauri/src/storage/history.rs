use super::{
    Store,
    training::{SessionSummary, StoreResult, map_session_summary_row},
};
use chrono::NaiveDate;
use rusqlite::params;

impl Store {
    pub fn history_page(
        &self,
        pending: bool,
        today: NaiveDate,
        offset: u32,
    ) -> StoreResult<Vec<SessionSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT s.id, s.plan_name, s.training_date, s.status, s.started_at, s.ended_at
             FROM training_session s WHERE s.status IN ('completed','partial','aborted')
             AND (?1=0 OR (s.training_date < ?2 AND NOT EXISTS (
                 SELECT 1 FROM training_session_feedback f WHERE f.session_id=s.id)
                 AND EXISTS (SELECT 1 FROM training_occurrence o
                   JOIN training_occurrence_result r ON r.occurrence_id=o.id
                   WHERE o.session_id=s.id AND r.outcome <> 'not_completed'
                   AND json_extract(o.snapshot_json,'$.phase')='main'
                   AND json_extract(o.snapshot_json,'$.exercise.supporting')=0
                   AND json_array_length(o.snapshot_json,'$.exercise.bodyAreas')>0)))
             ORDER BY s.training_date DESC, s.started_at DESC, s.id DESC LIMIT 21 OFFSET ?3",
        )?;
        let rows = stmt.query_map(
            params![pending, today.to_string(), offset],
            map_session_summary_row,
        )?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}
