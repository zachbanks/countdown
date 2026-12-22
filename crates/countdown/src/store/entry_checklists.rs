//! Checklists: the items for one `(entry, occurrence)`.

use super::rows::{local_text, opt_ts, parse_local, ts};
use super::{Store, StoreResult};
use crate::model::{Checklist, ChecklistItem};
use chrono::NaiveDateTime;
use rusqlite::{OptionalExtension, params};

impl Store {
    /// The checklist of one occurrence of an entry, with its items.
    pub fn checklist(&self, entry_id: i64, occurrence: u32) -> StoreResult<Option<Checklist>> {
        let head = self
            .conn
            .query_row(
                "SELECT id, due_local FROM checklists WHERE entry_id = ?1 AND occurrence = ?2",
                params![entry_id, occurrence],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
            )
            .optional()?;
        let Some((id, due)) = head else {
            return Ok(None);
        };
        Ok(Some(Checklist {
            id,
            entry_id,
            occurrence,
            due_local: parse_local(&due)?,
            items: self.checklist_items(id)?,
        }))
    }

    fn checklist_items(&self, checklist_id: i64) -> StoreResult<Vec<ChecklistItem>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT i.id, i.text, i.done_at, i.template_id, t.name
             FROM checklist_items i LEFT JOIN checklist_templates t ON t.id = i.template_id
             WHERE i.checklist_id = ?1 ORDER BY i.position",
        )?;
        let rows = stmt.query_map([checklist_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })?;
        let mut items = Vec::new();
        for row in rows {
            let (id, text, done_at, template_id, template): RawItem = row?;
            items.push(ChecklistItem {
                id,
                text,
                done_at: opt_ts(done_at)?,
                template_id,
                template,
            });
        }
        Ok(items)
    }

    /// Inserts or updates the checklist of `(entry_id, occurrence)` and
    /// replaces its items. Saved items keep their ids. Returns its id.
    pub fn save_checklist(&self, c: &Checklist) -> StoreResult<i64> {
        let tx = self.conn.unchecked_transaction()?;
        let id: i64 = tx.query_row(
            "INSERT INTO checklists (entry_id, occurrence, due_local) VALUES (?1, ?2, ?3)
             ON CONFLICT(entry_id, occurrence) DO UPDATE SET due_local = excluded.due_local
             RETURNING id",
            params![c.entry_id, c.occurrence, local_text(c.due_local)],
            |r| r.get(0),
        )?;
        tx.execute("DELETE FROM checklist_items WHERE checklist_id = ?1", [id])?;
        // Kept items first, so a new item's id can't take a kept one's.
        let mut items: Vec<_> = c.items.iter().enumerate().collect();
        items.sort_by_key(|(_, item)| item.id == 0);
        for (position, item) in items {
            tx.execute(
                "INSERT INTO checklist_items (id, checklist_id, position, text, done_at, template_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    (item.id != 0).then_some(item.id),
                    id,
                    position,
                    item.text,
                    item.done_at.map(ts),
                    item.template_id
                ],
            )?;
        }
        tx.commit()?;
        Ok(id)
    }

    /// The newest checklist with items from before `occurrence`.
    pub fn previous_checklist(
        &self,
        entry_id: i64,
        occurrence: u32,
    ) -> StoreResult<Option<Checklist>> {
        let before: Option<u32> = self
            .conn
            .query_row(
                "SELECT c.occurrence FROM checklists c
                 WHERE c.entry_id = ?1 AND c.occurrence < ?2
                 AND EXISTS (SELECT 1 FROM checklist_items i WHERE i.checklist_id = c.id)
                 ORDER BY c.occurrence DESC LIMIT 1",
                params![entry_id, occurrence],
                |r| r.get(0),
            )
            .optional()?;
        match before {
            Some(n) => self.checklist(entry_id, n),
            None => Ok(None),
        }
    }

    /// Starts `occurrence`'s checklist as a copy of the previous one's
    /// items, all unticked. Does nothing if it has one or there is none
    /// to copy.
    pub fn carry_checklist(
        &self,
        entry_id: i64,
        occurrence: u32,
        due_local: NaiveDateTime,
    ) -> StoreResult<()> {
        if self.checklist(entry_id, occurrence)?.is_some() {
            return Ok(());
        }
        let Some(previous) = self.previous_checklist(entry_id, occurrence)? else {
            return Ok(());
        };
        let items = previous
            .items
            .into_iter()
            .map(|i| ChecklistItem {
                id: 0,
                done_at: None,
                ..i
            })
            .collect();
        let next = Checklist {
            id: 0,
            entry_id,
            occurrence,
            due_local,
            items,
        };
        self.save_checklist(&next).map(|_| ())
    }

    /// Every checklist due in `[from, to)` (home-zone wall-clock), by
    /// due time.
    pub fn checklists_due(
        &self,
        from: NaiveDateTime,
        to: NaiveDateTime,
    ) -> StoreResult<Vec<Checklist>> {
        let mut stmt = self.conn.prepare(
            "SELECT entry_id, occurrence FROM checklists
             WHERE due_local >= ?1 AND due_local < ?2 ORDER BY due_local, entry_id",
        )?;
        let keys = stmt
            .query_map(params![local_text(from), local_text(to)], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?
            .collect::<rusqlite::Result<Vec<(i64, u32)>>>()?;
        let mut found = Vec::new();
        for (entry_id, occurrence) in keys {
            found.extend(self.checklist(entry_id, occurrence)?);
        }
        Ok(found)
    }

    /// Moves the due time of an occurrence's checklist, if it has one.
    pub fn set_checklist_due(
        &self,
        entry_id: i64,
        occurrence: u32,
        due_local: NaiveDateTime,
    ) -> StoreResult<()> {
        self.conn.execute(
            "UPDATE checklists SET due_local = ?3 WHERE entry_id = ?1 AND occurrence = ?2",
            params![entry_id, occurrence, local_text(due_local)],
        )?;
        Ok(())
    }
}

type RawItem = (i64, String, Option<String>, Option<i64>, Option<String>);
