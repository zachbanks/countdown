//! An entry's checklist: the items for its current occurrence. Apply
//! copies a checklist template's items; nothing stays linked to it.

use super::checklists::{check_count, has_item, item_text};
use super::{App, AppError, AppResult};
use crate::model::{Checklist, ChecklistItem};
use crate::store::Store;
use crate::view::{ChecklistSummary, target_in_home};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// One line of a replaced list. Items sent with an `id` keep their
/// done state.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChecklistItemInput {
    pub id: Option<i64>,
    pub text: String,
}

/// A change to one item. `done` sets (never toggles) it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChecklistItemPatch {
    pub done: Option<bool>,
    pub text: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChecklistView {
    /// 0 while the entry has no checklist yet.
    pub id: i64,
    pub entry_id: i64,
    pub occurrence: u32,
    pub due_date: NaiveDate,
    pub total: usize,
    pub done: usize,
    pub complete: bool,
    pub items: Vec<ChecklistItemView>,
    /// The result of the last earlier occurrence that had items.
    pub last_time: Option<ChecklistSummary>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChecklistItemView {
    pub id: i64,
    pub text: String,
    pub done: bool,
    pub done_at: Option<DateTime<Utc>>,
    /// The checklist template it came from, while that exists.
    pub template: Option<String>,
}

impl From<&Checklist> for ChecklistView {
    fn from(c: &Checklist) -> Self {
        let summary = ChecklistSummary::of(c);
        ChecklistView {
            id: c.id,
            entry_id: c.entry_id,
            occurrence: c.occurrence,
            due_date: c.due_local.date(),
            total: c.items.len(),
            done: summary.map_or(0, |s| s.done),
            complete: summary.is_some_and(|s| s.complete),
            items: c.items.iter().map(item_view).collect(),
            last_time: None,
        }
    }
}

fn item_view(i: &ChecklistItem) -> ChecklistItemView {
    ChecklistItemView {
        id: i.id,
        text: i.text.clone(),
        done: i.done_at.is_some(),
        done_at: i.done_at,
        template: i.template.clone(),
    }
}

fn new_item(text: String, template_id: Option<i64>) -> ChecklistItem {
    ChecklistItem {
        id: 0,
        text,
        done_at: None,
        template_id,
        template: None,
    }
}

impl App {
    /// The checklist of the entry's current occurrence; empty (id 0)
    /// when it has none.
    pub fn entry_checklist(&self, entry_id: i64) -> AppResult<ChecklistView> {
        let checklist = self.current_checklist(entry_id)?;
        with_last_time(&self.db(), &checklist)
    }

    fn current_checklist(&self, entry_id: i64) -> AppResult<Checklist> {
        let db = self.db();
        let entry = db
            .entry(entry_id)?
            .ok_or_else(|| AppError::not_found("entry"))?;
        let home = db.settings()?.home_zone;
        let checklist = db.checklist(entry.id, entry.occurrence)?;
        Ok(checklist.unwrap_or_else(|| Checklist {
            id: 0,
            entry_id,
            occurrence: entry.occurrence,
            due_local: target_in_home(&entry.target(), home),
            items: Vec::new(),
        }))
    }

    /// Appends a checklist template's items, skipping ones already there.
    pub fn apply_checklist_template(
        &self,
        entry_id: i64,
        template_id: i64,
    ) -> AppResult<ChecklistView> {
        let template = self.db().checklist_template(template_id)?;
        let template = template.ok_or_else(|| AppError::not_found("checklist template"))?;
        self.change_checklist(entry_id, |c, _| {
            for text in template.items {
                if !has_item(c.items.iter().map(|i| &i.text), &text) {
                    c.items.push(new_item(text, Some(template_id)));
                }
            }
            Ok(())
        })
    }

    /// Adds one item at the end; one already there is skipped.
    pub fn add_checklist_item(&self, entry_id: i64, text: &str) -> AppResult<ChecklistView> {
        let text = item_text(text)?;
        self.change_checklist(entry_id, |c, _| {
            if !has_item(c.items.iter().map(|i| &i.text), &text) {
                c.items.push(new_item(text, None));
            }
            Ok(())
        })
    }

    /// Replaces the list. Blank lines and repeats are dropped.
    pub fn replace_checklist(
        &self,
        entry_id: i64,
        input: Vec<ChecklistItemInput>,
    ) -> AppResult<ChecklistView> {
        self.change_checklist(entry_id, |c, _| {
            let mut items: Vec<ChecklistItem> = Vec::new();
            for line in input {
                if line.text.trim().is_empty()
                    || has_item(items.iter().map(|i| &i.text), &line.text)
                {
                    continue;
                }
                let mut item = match line.id {
                    Some(id) => find(c, id)?.clone(),
                    None => new_item(String::new(), None),
                };
                item.text = item_text(&line.text)?;
                items.push(item);
            }
            c.items = items;
            Ok(())
        })
    }

    /// Sets an item done or not done, or changes its text.
    pub fn update_checklist_item(
        &self,
        entry_id: i64,
        item_id: i64,
        patch: ChecklistItemPatch,
    ) -> AppResult<ChecklistView> {
        self.change_checklist(entry_id, |c, now| {
            if let Some(text) = &patch.text {
                let text = item_text(text)?;
                let others = c.items.iter().filter(|i| i.id != item_id).map(|i| &i.text);
                if has_item(others, &text) {
                    return Err(AppError::invalid(format!(
                        "\"{text}\" is already on the checklist"
                    )));
                }
                find_mut(c, item_id)?.text = text;
            }
            let item = find_mut(c, item_id)?;
            match patch.done {
                Some(true) => item.done_at = item.done_at.or(Some(now)),
                Some(false) => item.done_at = None,
                None => {}
            }
            Ok(())
        })
    }

    fn change_checklist(
        &self,
        entry_id: i64,
        change: impl FnOnce(&mut Checklist, DateTime<Utc>) -> AppResult<()>,
    ) -> AppResult<ChecklistView> {
        let mut checklist = self.current_checklist(entry_id)?;
        change(&mut checklist, self.now())?;
        check_count(checklist.items.len())?;
        let db = self.db();
        db.save_checklist(&checklist)?;
        // Re-read for the new item ids and their template names.
        let saved = db
            .checklist(entry_id, checklist.occurrence)?
            .expect("just saved");
        with_last_time(&db, &saved)
    }
}

pub(super) fn with_last_time(db: &Store, c: &Checklist) -> AppResult<ChecklistView> {
    let mut view = ChecklistView::from(c);
    let previous = db.previous_checklist(c.entry_id, c.occurrence)?;
    view.last_time = previous.as_ref().and_then(ChecklistSummary::of);
    Ok(view)
}

fn find(c: &Checklist, id: i64) -> AppResult<&ChecklistItem> {
    c.items
        .iter()
        .find(|i| i.id == id)
        .ok_or_else(|| AppError::not_found("checklist item"))
}

fn find_mut(c: &mut Checklist, id: i64) -> AppResult<&mut ChecklistItem> {
    c.items
        .iter_mut()
        .find(|i| i.id == id)
        .ok_or_else(|| AppError::not_found("checklist item"))
}
