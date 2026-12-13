-- Phase 7 plan authoring persistence (schema 3, format training-feedback.desktop).
-- Raw editing documents preserve incomplete user input verbatim; normalized prescriptions
-- and expanded occurrences live in training_plan_revision once a draft compiles cleanly.

CREATE TABLE IF NOT EXISTS plan_draft (
    revision_id TEXT PRIMARY KEY REFERENCES training_plan_revision (id),
    kind TEXT NOT NULL CHECK (kind IN ('new', 'copy', 'upgrade')),
    source_revision_id TEXT REFERENCES training_plan_revision (id),
    requested_base_number INTEGER CHECK (requested_base_number IS NULL OR requested_base_number BETWEEN 1 AND 999),
    format_version INTEGER NOT NULL CHECK (format_version > 0),
    document_json TEXT NOT NULL,
    is_complete INTEGER NOT NULL DEFAULT 0 CHECK (is_complete IN (0, 1)),
    issue_count INTEGER NOT NULL DEFAULT 0 CHECK (issue_count >= 0),
    occurrence_count INTEGER NOT NULL DEFAULT 0 CHECK (occurrence_count >= 0),
    original_file_name TEXT,
    original_bytes BLOB,
    original_sha256 TEXT CHECK (original_sha256 IS NULL OR length(original_sha256) = 64),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    CHECK ((original_bytes IS NULL) = (original_sha256 IS NULL))
) STRICT;

CREATE INDEX IF NOT EXISTS plan_draft_source
    ON plan_draft (source_revision_id);

-- Issued base numbers survive explicit deletion of a draft.
CREATE TABLE IF NOT EXISTS plan_number (
    base_number INTEGER PRIMARY KEY CHECK (base_number BETWEEN 1 AND 999),
    plan_id TEXT NOT NULL UNIQUE
) STRICT;

CREATE TABLE IF NOT EXISTS plan_revision_meta (
    revision_id TEXT PRIMARY KEY REFERENCES training_plan_revision (id),
    plan_id TEXT NOT NULL REFERENCES training_plan (id),
    base_number INTEGER NOT NULL REFERENCES plan_number (base_number),
    structural INTEGER NOT NULL CHECK (structural >= 0),
    dose INTEGER NOT NULL CHECK (dose >= 0),
    public_version TEXT NOT NULL UNIQUE CHECK (
        length(public_version) >= 13 AND substr(public_version, 1, 5) = 'plan-'
    ),
    created_at TEXT NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS plan_revision_meta_base
    ON plan_revision_meta (base_number);

CREATE INDEX IF NOT EXISTS plan_revision_meta_plan
    ON plan_revision_meta (plan_id, base_number);

-- Original imported file bytes are evidence and can never be rewritten in place.
CREATE TRIGGER IF NOT EXISTS plan_draft_original_immutable
    BEFORE UPDATE ON plan_draft
    WHEN (OLD.original_bytes IS NOT NULL AND NEW.original_bytes IS NOT OLD.original_bytes)
      OR (OLD.original_file_name IS NOT NULL AND NEW.original_file_name IS NOT OLD.original_file_name)
      OR (OLD.original_sha256 IS NOT NULL AND NEW.original_sha256 IS NOT OLD.original_sha256)
BEGIN
    SELECT RAISE(ABORT, '导入计划原件不可修改');
END;
