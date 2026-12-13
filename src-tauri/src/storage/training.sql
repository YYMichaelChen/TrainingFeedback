-- Phase 3 training persistence (schema 1, format training-feedback.desktop).
-- All timestamps are RFC 3339 UTC strings; training_date is an immutable YYYY-MM-DD string.

CREATE TABLE IF NOT EXISTS training_plan (
    id TEXT PRIMARY KEY,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS training_plan_revision (
    id TEXT PRIMARY KEY,
    plan_id TEXT NOT NULL REFERENCES training_plan (id),
    revision_number INTEGER NOT NULL CHECK (revision_number > 0),
    status TEXT NOT NULL CHECK (status IN ('draft', 'active', 'superseded')),
    name TEXT NOT NULL CHECK (status = 'draft' OR length(trim(name)) > 0),
    prescription_json TEXT NOT NULL,
    occurrences_json TEXT NOT NULL,
    edit_version INTEGER NOT NULL DEFAULT 1 CHECK (edit_version > 0),
    created_at TEXT NOT NULL,
    activated_at TEXT,
    UNIQUE (plan_id, revision_number)
);

CREATE UNIQUE INDEX IF NOT EXISTS training_one_active_revision_per_plan
    ON training_plan_revision (plan_id)
    WHERE status = 'active';

CREATE INDEX IF NOT EXISTS training_plan_revision_list
    ON training_plan_revision (plan_id, revision_number DESC);

CREATE TABLE IF NOT EXISTS training_session (
    id TEXT PRIMARY KEY,
    plan_revision_id TEXT NOT NULL REFERENCES training_plan_revision (id),
    plan_name TEXT NOT NULL CHECK (length(trim(plan_name)) > 0),
    training_date TEXT NOT NULL CHECK (length(training_date) = 10),
    status TEXT NOT NULL CHECK (status IN ('open', 'paused', 'completed', 'partial', 'aborted')),
    position INTEGER NOT NULL DEFAULT 0 CHECK (position >= 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version > 0),
    snapshot_json TEXT NOT NULL,
    started_at TEXT NOT NULL,
    paused_at TEXT,
    ended_at TEXT,
    abort_reason TEXT CHECK (
        abort_reason IS NULL
        OR abort_reason IN ('discomfort', 'pain_or_injury', 'urgent_interruption', 'insufficient_time', 'other')
    ),
    abort_note TEXT,
    CHECK (status IN ('open', 'paused') OR ended_at IS NOT NULL),
    CHECK (status = 'aborted' OR abort_reason IS NULL)
);

CREATE UNIQUE INDEX IF NOT EXISTS training_one_unfinished_session
    ON training_session ((1))
    WHERE status IN ('open', 'paused');

CREATE INDEX IF NOT EXISTS training_session_history_order
    ON training_session (training_date DESC, started_at DESC, id DESC);

CREATE TABLE IF NOT EXISTS training_occurrence (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES training_session (id),
    position INTEGER NOT NULL CHECK (position >= 0),
    action_id TEXT NOT NULL,
    group_id TEXT,
    round INTEGER CHECK (round IS NULL OR round > 0),
    side TEXT CHECK (side IS NULL OR side IN ('left', 'right')),
    batch_side TEXT CHECK (batch_side IS NULL OR batch_side IN ('left', 'right')),
    snapshot_json TEXT NOT NULL,
    UNIQUE (session_id, position)
);

CREATE TABLE IF NOT EXISTS training_batch (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES training_session (id),
    preview_token TEXT NOT NULL UNIQUE,
    occurrence_ids_json TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS training_occurrence_result (
    occurrence_id TEXT PRIMARY KEY REFERENCES training_occurrence (id),
    outcome TEXT NOT NULL CHECK (outcome IN ('exceeded', 'completed', 'partial', 'not_completed')),
    note TEXT NOT NULL,
    recorded_at TEXT NOT NULL,
    batch_id TEXT REFERENCES training_batch (id)
);

CREATE TABLE IF NOT EXISTS training_actual_set (
    occurrence_id TEXT NOT NULL REFERENCES training_occurrence (id),
    set_order INTEGER NOT NULL CHECK (set_order > 0),
    planned_set_order INTEGER CHECK (planned_set_order IS NULL OR planned_set_order > 0),
    recording_scope TEXT CHECK (recording_scope IS NULL OR recording_scope IN ('total', 'sides')),
    value REAL CHECK (value IS NULL OR value >= 0),
    unit TEXT NOT NULL CHECK (unit IN ('reps', 'seconds', 'minutes', 'breaths', 'free')),
    side TEXT CHECK (side IS NULL OR side IN ('left', 'right')),
    note TEXT NOT NULL,
    provenance TEXT NOT NULL CHECK (provenance IN ('prescription_confirmed', 'user_entered')),
    PRIMARY KEY (occurrence_id, set_order)
);

CREATE TABLE IF NOT EXISTS training_session_event (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES training_session (id),
    kind TEXT NOT NULL CHECK (
        kind IN (
            'started', 'navigated', 'result_recorded', 'round_completed',
            'result_retracted', 'paused', 'resumed', 'finished',
            'aborted', 'note_corrected'
        )
    ),
    occurred_at TEXT NOT NULL,
    facts_json TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS training_session_event_order
    ON training_session_event (session_id, occurred_at, id);

CREATE TABLE IF NOT EXISTS training_session_feedback (
    session_id TEXT PRIMARY KEY REFERENCES training_session (id),
    overall_note TEXT,
    submitted_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS training_session_feedback_area (
    session_id TEXT NOT NULL REFERENCES training_session_feedback (session_id),
    area_name TEXT NOT NULL CHECK (length(trim(area_name)) > 0),
    value TEXT CHECK (
        value IS NULL
        OR value IN ('significant_soreness', 'some_soreness', 'no_obvious_sensation', 'discomfort_or_injury')
    ),
    PRIMARY KEY (session_id, area_name)
);

-- Frozen snapshots, plan identity and training date can never be rewritten.
CREATE TRIGGER IF NOT EXISTS training_session_frozen_facts
    BEFORE UPDATE ON training_session
    WHEN NEW.plan_revision_id != OLD.plan_revision_id
      OR NEW.plan_name != OLD.plan_name
      OR NEW.training_date != OLD.training_date
      OR NEW.snapshot_json != OLD.snapshot_json
      OR NEW.started_at != OLD.started_at
BEGIN
    SELECT RAISE(ABORT, '训练会话的日期、开始时间和冻结快照不可修改');
END;

CREATE TRIGGER IF NOT EXISTS training_occurrence_frozen_snapshot
    BEFORE UPDATE ON training_occurrence
    WHEN NEW.session_id != OLD.session_id
      OR NEW.position != OLD.position
      OR NEW.snapshot_json != OLD.snapshot_json
BEGIN
    SELECT RAISE(ABORT, '已冻结的训练动作快照不可修改');
END;

CREATE TRIGGER IF NOT EXISTS training_session_event_append_only
    BEFORE UPDATE ON training_session_event
BEGIN
    SELECT RAISE(ABORT, '训练审计事件只能追加，不能修改');
END;

CREATE TRIGGER IF NOT EXISTS training_session_event_no_delete
    BEFORE DELETE ON training_session_event
BEGIN
    SELECT RAISE(ABORT, '训练审计事件只能追加，不能删除');
END;
