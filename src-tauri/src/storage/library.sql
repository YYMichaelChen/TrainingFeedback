-- Phase 6 exercise library persistence (schema 2, format training-feedback.desktop).
-- All timestamps are RFC 3339 UTC strings; user-supplied event dates/times stay verbatim.
-- Content pins and frozen snapshots are immutable; audit, review and governance events are append-only.

CREATE TABLE IF NOT EXISTS library_family (
    key TEXT PRIMARY KEY,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    created_at TEXT NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS library_version (
    content_sha256 TEXT PRIMARY KEY CHECK (length(content_sha256) = 64),
    exercise_key TEXT NOT NULL,
    origin TEXT NOT NULL CHECK (origin IN ('bundled', 'custom')),
    content_id TEXT NOT NULL,
    version INTEGER NOT NULL CHECK (version > 0),
    category TEXT NOT NULL CHECK (category IN ('main', 'supporting')),
    aliases_json TEXT NOT NULL,
    secondary_areas_json TEXT NOT NULL,
    pin_json TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 0 CHECK (enabled IN (0, 1)),
    reviewed INTEGER NOT NULL DEFAULT 0 CHECK (reviewed IN (0, 1)),
    removed_at TEXT,
    created_at TEXT NOT NULL,
    UNIQUE (origin, exercise_key, version)
) STRICT;

CREATE INDEX IF NOT EXISTS library_version_key_order
    ON library_version (origin, exercise_key, version DESC);

CREATE INDEX IF NOT EXISTS library_version_enabled
    ON library_version (enabled)
    WHERE enabled = 1;

CREATE TABLE IF NOT EXISTS library_asset (
    sha256 TEXT PRIMARY KEY CHECK (length(sha256) = 64),
    bytes BLOB NOT NULL CHECK (length(bytes) > 0),
    thumbnail BLOB NOT NULL CHECK (length(thumbnail) > 0),
    width INTEGER NOT NULL CHECK (width > 0),
    height INTEGER NOT NULL CHECK (height > 0),
    created_at TEXT NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS library_version_asset (
    content_sha256 TEXT NOT NULL REFERENCES library_version (content_sha256),
    asset_sha256 TEXT NOT NULL REFERENCES library_asset (sha256),
    path TEXT NOT NULL CHECK (length(trim(path)) > 0),
    PRIMARY KEY (content_sha256, asset_sha256)
) STRICT;

CREATE INDEX IF NOT EXISTS library_version_asset_lookup
    ON library_version_asset (asset_sha256);

CREATE TABLE IF NOT EXISTS library_frozen_pin (
    content_sha256 TEXT PRIMARY KEY REFERENCES library_version (content_sha256),
    pin_json TEXT NOT NULL,
    frozen_at TEXT NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS library_frozen_asset (
    content_sha256 TEXT NOT NULL REFERENCES library_frozen_pin (content_sha256),
    asset_sha256 TEXT NOT NULL REFERENCES library_asset (sha256),
    PRIMARY KEY (content_sha256, asset_sha256)
) STRICT;

CREATE TABLE IF NOT EXISTS library_alias (
    id TEXT PRIMARY KEY,
    exercise_key TEXT NOT NULL,
    alias TEXT NOT NULL CHECK (length(trim(alias)) > 0),
    created_at TEXT NOT NULL,
    UNIQUE (exercise_key, alias)
) STRICT;

CREATE TABLE IF NOT EXISTS library_review_attachment (
    sha256 TEXT PRIMARY KEY CHECK (length(sha256) = 64),
    file_name TEXT NOT NULL CHECK (length(trim(file_name)) > 0),
    bytes BLOB NOT NULL CHECK (length(bytes) > 0),
    created_at TEXT NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS library_review (
    id TEXT PRIMARY KEY,
    content_sha256 TEXT NOT NULL REFERENCES library_version (content_sha256),
    conclusion TEXT NOT NULL CHECK (conclusion IN ('approved', 'insufficient_information', 'rejected')),
    status TEXT NOT NULL CHECK (status IN ('approved', 'insufficient_information', 'rejected', 'revoked')),
    reviewer TEXT NOT NULL CHECK (length(trim(reviewer)) > 0),
    occurred_at TEXT,
    confirmed_at TEXT NOT NULL,
    response_text TEXT NOT NULL,
    attachment_sha256 TEXT REFERENCES library_review_attachment (sha256),
    revoked_at TEXT,
    revoke_reason TEXT,
    created_at TEXT NOT NULL,
    CHECK ((status = 'revoked') = (revoked_at IS NOT NULL))
) STRICT;

CREATE INDEX IF NOT EXISTS library_review_version_order
    ON library_review (content_sha256, created_at DESC, id DESC);

CREATE INDEX IF NOT EXISTS library_review_active
    ON library_review (content_sha256)
    WHERE status != 'revoked';

CREATE TABLE IF NOT EXISTS library_review_event (
    id TEXT PRIMARY KEY,
    review_id TEXT NOT NULL REFERENCES library_review (id),
    kind TEXT NOT NULL CHECK (kind IN ('recorded', 'revoked')),
    occurred_at TEXT NOT NULL,
    note TEXT NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS library_review_event_order
    ON library_review_event (review_id, occurred_at, id);

CREATE TABLE IF NOT EXISTS library_request (
    id TEXT PRIMARY KEY,
    action TEXT NOT NULL CHECK (action IN ('removal', 'restore')),
    status TEXT NOT NULL CHECK (status IN ('requested', 'reviewed', 'approved', 'applied', 'rejected', 'cancelled')),
    reason TEXT NOT NULL CHECK (length(trim(reason)) > 0),
    impact_json TEXT NOT NULL,
    impact_hash TEXT NOT NULL CHECK (length(impact_hash) = 64),
    occurred_at TEXT,
    requested_at TEXT NOT NULL,
    applied_at TEXT,
    resolution_note TEXT NOT NULL DEFAULT '',
    CHECK ((status = 'applied') = (applied_at IS NOT NULL))
) STRICT;

CREATE INDEX IF NOT EXISTS library_request_order
    ON library_request (requested_at DESC, id DESC);

CREATE INDEX IF NOT EXISTS library_request_status
    ON library_request (status, requested_at DESC);

CREATE TABLE IF NOT EXISTS library_request_target (
    request_id TEXT NOT NULL REFERENCES library_request (id),
    content_sha256 TEXT NOT NULL REFERENCES library_version (content_sha256),
    PRIMARY KEY (request_id, content_sha256)
) STRICT;

CREATE INDEX IF NOT EXISTS library_request_target_version
    ON library_request_target (content_sha256);

CREATE TABLE IF NOT EXISTS library_request_event (
    id TEXT PRIMARY KEY,
    request_id TEXT NOT NULL REFERENCES library_request (id),
    kind TEXT NOT NULL CHECK (kind IN ('requested', 'reviewed', 'approved', 'applied', 'rejected', 'cancelled')),
    occurred_at TEXT NOT NULL,
    note TEXT NOT NULL,
    impact_hash TEXT NOT NULL CHECK (length(impact_hash) = 64),
    impact_json TEXT NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS library_request_event_order
    ON library_request_event (request_id, occurred_at, id);

CREATE TABLE IF NOT EXISTS library_audit_event (
    id TEXT PRIMARY KEY,
    occurred_at TEXT NOT NULL,
    action TEXT NOT NULL,
    exercise_key TEXT,
    exercise_ref TEXT,
    request_id TEXT,
    review_id TEXT,
    summary TEXT NOT NULL,
    details_json TEXT NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS library_audit_event_order
    ON library_audit_event (occurred_at DESC, id DESC);

CREATE INDEX IF NOT EXISTS library_audit_event_version
    ON library_audit_event (exercise_ref, occurred_at DESC);

CREATE TABLE IF NOT EXISTS library_audit_export (
    id TEXT PRIMARY KEY,
    exported_at TEXT NOT NULL,
    format TEXT NOT NULL CHECK (format IN ('json', 'csv', 'markdown')),
    event_count INTEGER NOT NULL CHECK (event_count >= 0),
    file_sha256 TEXT NOT NULL CHECK (length(file_sha256) = 64)
) STRICT;

-- Immutable content and asset payloads.
CREATE TRIGGER IF NOT EXISTS library_version_content_immutable
    BEFORE UPDATE ON library_version
    WHEN NEW.content_sha256 != OLD.content_sha256
      OR NEW.exercise_key != OLD.exercise_key
      OR NEW.origin != OLD.origin
      OR NEW.content_id != OLD.content_id
      OR NEW.version != OLD.version
      OR NEW.category != OLD.category
      OR NEW.aliases_json != OLD.aliases_json
      OR NEW.secondary_areas_json != OLD.secondary_areas_json
      OR NEW.pin_json != OLD.pin_json
      OR NEW.created_at != OLD.created_at
BEGIN
    SELECT RAISE(ABORT, '动作内容版本与快照不可修改');
END;

CREATE TRIGGER IF NOT EXISTS library_version_no_delete
    BEFORE DELETE ON library_version
BEGIN
    SELECT RAISE(ABORT, '动作版本记录只能追加，不能删除');
END;

CREATE TRIGGER IF NOT EXISTS library_asset_immutable
    BEFORE UPDATE ON library_asset
BEGIN
    SELECT RAISE(ABORT, '已校验图片资源不可修改');
END;

CREATE TRIGGER IF NOT EXISTS library_asset_no_delete
    BEFORE DELETE ON library_asset
BEGIN
    SELECT RAISE(ABORT, '图片资源被历史快照引用，不能删除');
END;

CREATE TRIGGER IF NOT EXISTS library_frozen_pin_append_only
    BEFORE UPDATE ON library_frozen_pin
BEGIN
    SELECT RAISE(ABORT, '冻结动作快照不可修改');
END;

CREATE TRIGGER IF NOT EXISTS library_frozen_pin_no_delete
    BEFORE DELETE ON library_frozen_pin
BEGIN
    SELECT RAISE(ABORT, '冻结动作快照不可删除');
END;

CREATE TRIGGER IF NOT EXISTS library_review_attachment_no_delete
    BEFORE DELETE ON library_review_attachment
BEGIN
    SELECT RAISE(ABORT, '审核原件不可删除');
END;

CREATE TRIGGER IF NOT EXISTS library_review_event_append_only
    BEFORE UPDATE ON library_review_event
BEGIN
    SELECT RAISE(ABORT, '审核事件只能追加，不能修改');
END;

CREATE TRIGGER IF NOT EXISTS library_review_event_no_delete
    BEFORE DELETE ON library_review_event
BEGIN
    SELECT RAISE(ABORT, '审核事件只能追加，不能删除');
END;

CREATE TRIGGER IF NOT EXISTS library_request_event_append_only
    BEFORE UPDATE ON library_request_event
BEGIN
    SELECT RAISE(ABORT, '管理申请事件只能追加，不能修改');
END;

CREATE TRIGGER IF NOT EXISTS library_request_event_no_delete
    BEFORE DELETE ON library_request_event
BEGIN
    SELECT RAISE(ABORT, '管理申请事件只能追加，不能删除');
END;

CREATE TRIGGER IF NOT EXISTS library_audit_event_append_only
    BEFORE UPDATE ON library_audit_event
BEGIN
    SELECT RAISE(ABORT, '动作库审计事件只能追加，不能修改');
END;

CREATE TRIGGER IF NOT EXISTS library_audit_event_no_delete
    BEFORE DELETE ON library_audit_event
BEGIN
    SELECT RAISE(ABORT, '动作库审计事件只能追加，不能删除');
END;
