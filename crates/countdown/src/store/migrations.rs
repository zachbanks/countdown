//! The schema, as steps. Each step moves the schema up one version
//! (`PRAGMA user_version`); a step never changes once shipped.

pub(super) const MIGRATIONS: &[&str] = &[
    r#"
CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE TABLE templates (
    id             INTEGER PRIMARY KEY,
    name           TEXT NOT NULL UNIQUE COLLATE NOCASE,
    offsets        TEXT NOT NULL,
    channels       TEXT,
    color          TEXT,
    priority       TEXT NOT NULL DEFAULT 'normal',
    repeats_yearly INTEGER NOT NULL DEFAULT 0,
    is_default     INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE entries (
    id             INTEGER PRIMARY KEY,
    title          TEXT NOT NULL,
    date_text      TEXT NOT NULL,
    target_local   TEXT NOT NULL,
    has_time       INTEGER NOT NULL,
    zone           TEXT,
    note           TEXT NOT NULL DEFAULT '',
    urls           TEXT NOT NULL DEFAULT '[]',
    template_id    INTEGER REFERENCES templates(id) ON DELETE SET NULL,
    color          TEXT,
    offsets        TEXT,
    channels       TEXT,
    priority       TEXT,
    repeats_yearly INTEGER,
    occurrence     INTEGER NOT NULL DEFAULT 0,
    state          TEXT NOT NULL DEFAULT 'active',
    created_at     TEXT NOT NULL,
    updated_at     TEXT NOT NULL,
    trashed_at     TEXT
);
CREATE TABLE alerts (
    id          INTEGER PRIMARY KEY,
    entry_id    INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
    occurrence  INTEGER NOT NULL,
    offset_text TEXT NOT NULL,
    channel     TEXT NOT NULL,
    fire_at     TEXT NOT NULL,
    status      TEXT NOT NULL,
    attempts    INTEGER NOT NULL DEFAULT 0,
    next_try_at TEXT,
    late        INTEGER NOT NULL DEFAULT 0,
    last_error  TEXT,
    sent_at     TEXT
);
CREATE INDEX alerts_by_entry ON alerts(entry_id, occurrence);
CREATE INDEX alerts_by_status ON alerts(status);
INSERT INTO templates (name, offsets, color, priority, is_default) VALUES
    ('Default', '30d,7d,1d,0', NULL, 'normal', 1),
    ('Renewal', '90d,60d,30d,7d,0', '#d97706', 'normal', 0),
    ('Event', '7d,1d,2h,0', '#2563eb', 'high-day-of', 0);
"#,
    // The day-of alert ("0") became implied. Lists saved before then gain
    // it; an empty list still means no alerts. The app re-plans every
    // entry's alerts on its first tick.
    r#"
UPDATE entries SET offsets = offsets || ',0'
    WHERE offsets <> '' AND ',' || offsets || ',' NOT LIKE '%,0,%';
UPDATE templates SET offsets = offsets || ',0'
    WHERE offsets <> '' AND ',' || offsets || ',' NOT LIKE '%,0,%';
"#,
    // Repeats became a schedule ("2w", "1mo"; "" never; NULL on an entry
    // follows its template) instead of yes/no yearly. The current
    // occurrence is stored; NULL means "work it out from the yearly
    // occurrence count", which reading a row does.
    r#"
ALTER TABLE entries ADD COLUMN repeat TEXT;
UPDATE entries SET repeat = CASE repeats_yearly WHEN 1 THEN '1y' WHEN 0 THEN '' END;
ALTER TABLE entries DROP COLUMN repeats_yearly;
ALTER TABLE entries ADD COLUMN current_local TEXT;
ALTER TABLE templates ADD COLUMN repeat TEXT NOT NULL DEFAULT '';
UPDATE templates SET repeat = '1y' WHERE repeats_yearly = 1;
ALTER TABLE templates DROP COLUMN repeats_yearly;
"#,
    // Groups: a name entries are collected under on the board.
    "ALTER TABLE entries ADD COLUMN group_name TEXT;",
    // Home Assistant moved to a webhook: drop the old address, notify
    // service and access token, so no unused secret stays in the file.
    "DELETE FROM settings WHERE key IN ('notify.ha_url', 'notify.ha_service', 'notify.ha_token');",
    // Checklist templates: named lists of items, in order.
    r#"
CREATE TABLE checklist_templates (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL UNIQUE COLLATE NOCASE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE TABLE checklist_template_items (
    id          INTEGER PRIMARY KEY,
    template_id INTEGER NOT NULL REFERENCES checklist_templates(id) ON DELETE CASCADE,
    position    INTEGER NOT NULL,
    text        TEXT NOT NULL
);
CREATE INDEX checklist_template_items_by_template
    ON checklist_template_items(template_id, position);
"#,
    // Checklists: the items for one occurrence of one entry.
    r#"
CREATE TABLE checklists (
    id         INTEGER PRIMARY KEY,
    entry_id   INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
    occurrence INTEGER NOT NULL,
    due_local  TEXT NOT NULL,
    UNIQUE (entry_id, occurrence)
);
CREATE TABLE checklist_items (
    id           INTEGER PRIMARY KEY,
    checklist_id INTEGER NOT NULL REFERENCES checklists(id) ON DELETE CASCADE,
    position     INTEGER NOT NULL,
    text         TEXT NOT NULL,
    done_at      TEXT,
    template_id  INTEGER REFERENCES checklist_templates(id) ON DELETE SET NULL
);
CREATE INDEX checklist_items_by_checklist ON checklist_items(checklist_id, position);
CREATE INDEX checklists_by_due ON checklists(due_local);
"#,
    // The detailed countdown in the last 7 days, per entry; on for all.
    "ALTER TABLE entries ADD COLUMN detailed_countdown INTEGER NOT NULL DEFAULT 1;",
];
