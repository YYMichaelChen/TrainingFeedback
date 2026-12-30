use super::*;

pub(super) fn load_session(conn: &Connection, session_id: &str) -> StoreResult<Option<Session>> {
    let header = conn
        .query_row(
            "SELECT id, plan_revision_id, plan_name, training_date, status, position, version, started_at, paused_at, ended_at, abort_reason, abort_note, snapshot_json \
             FROM training_session WHERE id = ?1",
            [session_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, u32>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, Option<String>>(8)?,
                    row.get::<_, Option<String>>(9)?,
                    row.get::<_, Option<String>>(10)?,
                    row.get::<_, Option<String>>(11)?,
                    row.get::<_, String>(12)?,
                ))
            },
        )
        .optional()?;
    let Some((
        id,
        plan_revision_id,
        plan_name,
        training_date,
        status,
        position,
        version,
        started_at,
        paused_at,
        ended_at,
        abort_reason,
        abort_note,
        snapshot_json,
    )) = header
    else {
        return Ok(None);
    };
    let snapshot: SessionSnapshot = serde_json::from_str(&snapshot_json)?;

    let mut actual_sets_by_occurrence: HashMap<String, Vec<ActualSet>> = HashMap::new();
    {
        let mut stmt = conn.prepare(
            "SELECT s.occurrence_id, s.set_order, s.planned_set_order, s.recording_scope, s.value, s.unit, s.side, s.note, s.provenance \
             FROM training_actual_set s \
             JOIN training_occurrence o ON o.id = s.occurrence_id \
             WHERE o.session_id = ?1 ORDER BY s.occurrence_id, s.set_order",
        )?;
        let rows = stmt.query_map([session_id], |row| {
            let scope = row.get::<_, Option<String>>(3)?;
            let unit: String = row.get(5)?;
            let side = row.get::<_, Option<String>>(6)?;
            let provenance: String = row.get(8)?;
            Ok((
                row.get::<_, String>(0)?,
                ActualSet {
                    order: row.get::<_, u32>(1)?,
                    planned_set_order: row.get(2)?,
                    recording_scope: scope
                        .map(|s| RecordingScope::from_db(&s))
                        .transpose()
                        .map_err(|_| rusqlite::Error::InvalidQuery)?,
                    value: row.get(4)?,
                    unit: parse_unit(&unit).map_err(|_| rusqlite::Error::InvalidQuery)?,
                    side: parse_side(side).map_err(|_| rusqlite::Error::InvalidQuery)?,
                    note: row.get(7)?,
                    provenance: DoseProvenance::from_db(&provenance)
                        .map_err(|_| rusqlite::Error::InvalidQuery)?,
                },
            ))
        })?;
        for row in rows {
            let (occurrence_id, set) = row?;
            actual_sets_by_occurrence
                .entry(occurrence_id)
                .or_default()
                .push(set);
        }
    }

    let mut occurrences = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT o.id, o.position, o.snapshot_json, r.outcome, r.note, r.recorded_at, r.batch_id \
             FROM training_occurrence o \
             LEFT JOIN training_occurrence_result r ON r.occurrence_id = o.id \
             WHERE o.session_id = ?1 ORDER BY o.position",
        )?;
        let rows = stmt.query_map([session_id], |row| {
            let outcome = row.get::<_, Option<String>>(3)?;
            let recorded_at = row.get::<_, Option<String>>(5)?;
            let note = row.get::<_, Option<String>>(4)?;
            let batch_id = row.get::<_, Option<String>>(6)?;
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, u32>(1)?,
                row.get::<_, String>(2)?,
                outcome.zip(recorded_at).map(|(outcome, recorded_at)| {
                    (outcome, note.unwrap_or_default(), recorded_at, batch_id)
                }),
            ))
        })?;
        for row in rows {
            let (occurrence_id, position, snapshot_json, raw_result) = row?;
            let result = raw_result
                .map(|(outcome, note, recorded_at, batch_id)| {
                    let outcome = ExerciseResult::from_db(&outcome)?;
                    let recorded_at = parse_ts(&recorded_at)?;
                    Ok::<OccurrenceResult, &'static str>(OccurrenceResult {
                        outcome,
                        actual_sets: actual_sets_by_occurrence
                            .remove(&occurrence_id)
                            .unwrap_or_default(),
                        note,
                        recorded_at,
                        batch_id,
                    })
                })
                .transpose()?;
            occurrences.push(SessionOccurrence {
                id: occurrence_id,
                position,
                frozen: serde_json::from_str(&snapshot_json)?,
                result,
            });
        }
    }

    let mut batches = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT id, preview_token, occurrence_ids_json, created_at \
             FROM training_batch WHERE session_id = ?1 ORDER BY created_at, rowid",
        )?;
        let rows = stmt.query_map([session_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?;
        for row in rows {
            let (batch_id, preview_token, ids_json, created_at) = row?;
            batches.push(SessionBatch {
                id: batch_id,
                preview_token,
                occurrence_ids: serde_json::from_str(&ids_json)?,
                created_at: parse_ts(&created_at)?,
            });
        }
    }

    let mut events = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT id, kind, occurred_at, facts_json FROM training_session_event \
             WHERE session_id = ?1 ORDER BY occurred_at, rowid",
        )?;
        let rows = stmt.query_map([session_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?;
        for row in rows {
            let (event_id, kind, occurred_at, facts_json) = row?;
            events.push(SessionEvent {
                id: event_id,
                kind: SessionEventKind::from_db(&kind)?,
                occurred_at: parse_ts(&occurred_at)?,
                facts: serde_json::from_str(&facts_json)?,
            });
        }
    }

    let feedback = load_feedback(conn, session_id)?;
    let mut session = Session {
        id,
        plan_revision_id,
        plan_name,
        snapshot,
        training_date: parse_date(&training_date)?,
        status: SessionStatus::from_db(&status)?,
        position,
        version: version as u64,
        started_at: parse_ts(&started_at)?,
        paused_at: paused_at.map(|v| parse_ts(&v)).transpose()?,
        ended_at: ended_at.map(|v| parse_ts(&v)).transpose()?,
        abort_reason: abort_reason.map(|v| AbortReason::from_db(&v)).transpose()?,
        abort_note,
        occurrences,
        batches,
        events,
        feedback,
    };
    let events = std::mem::take(&mut session.events);
    for event in &events {
        if event.kind == SessionEventKind::NoteCorrected {
            session.apply_note_correction(&event.facts);
        }
    }
    session.events = events;
    Ok(Some(session))
}

pub(super) fn load_feedback(
    conn: &Connection,
    session_id: &str,
) -> StoreResult<Option<NextDayFeedback>> {
    let header = conn
        .query_row(
            "SELECT overall_note, submitted_at FROM training_session_feedback WHERE session_id = ?1",
            [session_id],
            |row| Ok((row.get::<_, Option<String>>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()?;
    let Some((overall_note, submitted_at)) = header else {
        return Ok(None);
    };
    let mut stmt = conn.prepare(
        "SELECT area_name, value FROM training_session_feedback_area \
         WHERE session_id = ?1 ORDER BY rowid",
    )?;
    let rows = stmt.query_map([session_id], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
    })?;
    let mut areas = Vec::new();
    for row in rows {
        let (area, value) = row?;
        areas.push(FeedbackArea {
            area,
            value: value.map(|v| FeedbackValue::from_db(&v)).transpose()?,
        });
    }
    Ok(Some(NextDayFeedback {
        overall_note,
        submitted_at: parse_ts(&submitted_at)?,
        areas,
    }))
}
