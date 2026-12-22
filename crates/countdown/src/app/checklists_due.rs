//! Checklists due on a date: the Today banner, the Checklists tab and
//! `GET /api/v1/checklists/due`.

use super::entry_checklists::with_last_time;
use super::{App, AppError, AppResult, ChecklistView};
use crate::model::{AlertStatus, EntryState};
use chrono::{DateTime, Days, NaiveDate, Utc};
use serde::Serialize;

/// Most days one due query covers.
const MAX_DAYS: u32 = 31;

/// A due checklist, with its entry's title and pending alert times.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DueChecklist {
    #[serde(flatten)]
    pub checklist: ChecklistView,
    pub title: String,
    /// The checklist page.
    pub web_url: String,
    /// When that occurrence's pending alerts fire.
    pub alerts: Vec<DateTime<Utc>>,
}

impl App {
    /// Today's date in the home zone.
    pub fn today(&self) -> AppResult<NaiveDate> {
        Ok(self.now().with_timezone(&self.home_zone()?).date_naive())
    }

    /// Checklists with items due from `date` (default today) for `days`
    /// days (default 1, at most 31), from active and Done entries.
    pub fn checklists_due(
        &self,
        date: Option<NaiveDate>,
        days: Option<u32>,
    ) -> AppResult<Vec<DueChecklist>> {
        let days = days.unwrap_or(1);
        if !(1..=MAX_DAYS).contains(&days) {
            return Err(AppError::invalid(format!("days must be 1 to {MAX_DAYS}")));
        }
        let from = date.map_or_else(|| self.today(), Ok)?;
        let to = from
            .checked_add_days(Days::new(days.into()))
            .ok_or_else(|| AppError::invalid("that date is out of range"))?;
        let db = self.db();
        let mut due = Vec::new();
        for checklist in db.checklists_due(from.into(), to.into())? {
            let Some(entry) = db.entry(checklist.entry_id)? else {
                continue;
            };
            if checklist.items.is_empty()
                || !matches!(entry.state, EntryState::Active | EntryState::Done)
            {
                continue;
            }
            let alerts = db.alerts_for(entry.id)?;
            let pending = alerts
                .iter()
                .filter(|a| {
                    a.occurrence == checklist.occurrence && a.status == AlertStatus::Pending
                })
                .map(|a| a.fire_at);
            due.push(DueChecklist {
                checklist: with_last_time(&db, &checklist)?,
                title: entry.title,
                web_url: format!("{}/entries/{}/checklist", self.config.public_url, entry.id),
                alerts: pending.collect(),
            });
        }
        Ok(due)
    }
}
