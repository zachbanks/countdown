//! Checklist templates: a name and its items, in order.

use super::rows::parse_ts;
use super::{Store, StoreResult, ts};
use crate::model::ChecklistTemplate;
use rusqlite::{OptionalExtension, params};

impl Store {
    /// Every checklist template, A to Z.
    pub fn checklist_templates(&self) -> StoreResult<Vec<ChecklistTemplate>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, created_at, updated_at FROM checklist_templates
             ORDER BY name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], template_row)?;
        let heads = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        heads.into_iter().map(|h| self.with_items(h)).collect()
    }

    pub fn checklist_template(&self, id: i64) -> StoreResult<Option<ChecklistTemplate>> {
        let head = self
            .conn
            .query_row(
                "SELECT id, name, created_at, updated_at FROM checklist_templates WHERE id = ?1",
                [id],
                template_row,
            )
            .optional()?;
        head.map(|h| self.with_items(h)).transpose()
    }

    /// The id of the checklist template named `name` (ignoring case).
    pub fn checklist_template_id(&self, name: &str) -> StoreResult<Option<i64>> {
        let sql = "SELECT id FROM checklist_templates WHERE name = ?1 COLLATE NOCASE";
        Ok(self.conn.query_row(sql, [name], |r| r.get(0)).optional()?)
    }

    /// Inserts (id 0) or updates a checklist template and replaces its
    /// items. Returns its id.
    pub fn save_checklist_template(&self, t: &ChecklistTemplate) -> StoreResult<i64> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO checklist_templates (id, name, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET name = excluded.name,
             updated_at = excluded.updated_at",
            params![
                (t.id != 0).then_some(t.id),
                t.name,
                ts(t.created_at),
                ts(t.updated_at)
            ],
        )?;
        let id = self.saved_id(t.id);
        tx.execute(
            "DELETE FROM checklist_template_items WHERE template_id = ?1",
            [id],
        )?;
        for (position, text) in t.items.iter().enumerate() {
            tx.execute(
                "INSERT INTO checklist_template_items (template_id, position, text)
                 VALUES (?1, ?2, ?3)",
                params![id, position, text],
            )?;
        }
        tx.commit()?;
        Ok(id)
    }

    /// Deletes a checklist template; false if there is none.
    pub fn delete_checklist_template(&self, id: i64) -> StoreResult<bool> {
        let sql = "DELETE FROM checklist_templates WHERE id = ?1";
        Ok(self.conn.execute(sql, [id])? == 1)
    }

    fn with_items(&self, head: TemplateHead) -> StoreResult<ChecklistTemplate> {
        let (id, name, created_at, updated_at) = head;
        let mut stmt = self.conn.prepare_cached(
            "SELECT text FROM checklist_template_items WHERE template_id = ?1 ORDER BY position",
        )?;
        let items = stmt
            .query_map([id], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(ChecklistTemplate {
            id,
            name,
            items,
            created_at: parse_ts(&created_at)?,
            updated_at: parse_ts(&updated_at)?,
        })
    }
}

type TemplateHead = (i64, String, String, String);

fn template_row(r: &rusqlite::Row) -> rusqlite::Result<TemplateHead> {
    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
}
