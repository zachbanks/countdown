//! Checklist templates: create, read, change and delete them. Items are
//! cleaned the same way everywhere: trimmed, blanks and repeats dropped.

use super::{App, AppError, AppResult};
use crate::model::ChecklistTemplate;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Longest checklist template name, in characters.
const MAX_NAME: usize = 60;
/// Longest item, in characters.
const MAX_ITEM: usize = 200;
/// Most items in one template or checklist.
pub(super) const MAX_ITEMS: usize = 100;

/// Fields to create or change a checklist template. Absent fields are
/// left alone; `items` replaces the whole list.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChecklistTemplateInput {
    pub name: Option<String>,
    pub items: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChecklistTemplateView {
    pub id: i64,
    pub name: String,
    pub items: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ChecklistTemplate> for ChecklistTemplateView {
    fn from(t: ChecklistTemplate) -> Self {
        ChecklistTemplateView {
            id: t.id,
            name: t.name,
            items: t.items,
            created_at: t.created_at,
            updated_at: t.updated_at,
        }
    }
}

impl App {
    /// Every checklist template, A to Z.
    pub fn checklist_templates(&self) -> AppResult<Vec<ChecklistTemplateView>> {
        let templates = self.db().checklist_templates()?;
        Ok(templates.into_iter().map(Into::into).collect())
    }

    pub fn checklist_template(&self, id: i64) -> AppResult<ChecklistTemplateView> {
        Ok(self.load_checklist_template(id)?.into())
    }

    pub fn create_checklist_template(
        &self,
        input: ChecklistTemplateInput,
    ) -> AppResult<ChecklistTemplateView> {
        if input.name.is_none() {
            return Err(AppError::invalid("a checklist template needs a name"));
        }
        let now = self.now();
        let template = ChecklistTemplate {
            id: 0,
            name: String::new(),
            items: Vec::new(),
            created_at: now,
            updated_at: now,
        };
        self.save_checklist_template(template, input)
    }

    pub fn update_checklist_template(
        &self,
        id: i64,
        input: ChecklistTemplateInput,
    ) -> AppResult<ChecklistTemplateView> {
        let mut template = self.load_checklist_template(id)?;
        template.updated_at = self.now();
        self.save_checklist_template(template, input)
    }

    /// Deletes a checklist template. Checklists made from it keep their
    /// items.
    pub fn delete_checklist_template(&self, id: i64) -> AppResult<()> {
        if self.db().delete_checklist_template(id)? {
            Ok(())
        } else {
            Err(AppError::not_found("checklist template"))
        }
    }

    fn load_checklist_template(&self, id: i64) -> AppResult<ChecklistTemplate> {
        self.db()
            .checklist_template(id)?
            .ok_or_else(|| AppError::not_found("checklist template"))
    }

    fn save_checklist_template(
        &self,
        mut template: ChecklistTemplate,
        input: ChecklistTemplateInput,
    ) -> AppResult<ChecklistTemplateView> {
        if let Some(name) = input.name {
            template.name = checklist_name(&name)?;
        }
        if let Some(items) = input.items {
            template.items = clean_items(&items)?;
        }
        let id = {
            let db = self.db();
            let taken = db.checklist_template_id(&template.name)?;
            if taken.is_some_and(|other| other != template.id) {
                return Err(AppError::new(
                    "conflict",
                    format!("a checklist template named \"{}\" exists", template.name),
                ));
            }
            db.save_checklist_template(&template)?
        };
        self.checklist_template(id)
    }
}

fn checklist_name(text: &str) -> AppResult<String> {
    let name = text.trim();
    if name.is_empty() {
        return Err(AppError::invalid("a checklist template needs a name"));
    }
    if name.chars().count() > MAX_NAME {
        return Err(AppError::invalid(format!(
            "a checklist template name can have at most {MAX_NAME} characters"
        )));
    }
    Ok(name.to_string())
}

/// Items as typed: trimmed, blank lines and repeats (ignoring case)
/// dropped, each at most [`MAX_ITEM`] characters and at most
/// [`MAX_ITEMS`] of them.
pub(super) fn clean_items(lines: &[String]) -> AppResult<Vec<String>> {
    let mut items: Vec<String> = Vec::new();
    for line in lines {
        let text = line.trim();
        if text.is_empty()
            || items
                .iter()
                .any(|i| i.to_lowercase() == text.to_lowercase())
        {
            continue;
        }
        if text.contains(['\n', '\r']) {
            return Err(AppError::invalid("a checklist item is one line"));
        }
        if text.chars().count() > MAX_ITEM {
            return Err(AppError::invalid(format!(
                "a checklist item can have at most {MAX_ITEM} characters"
            )));
        }
        items.push(text.to_string());
    }
    if items.len() > MAX_ITEMS {
        return Err(AppError::invalid(format!(
            "a checklist can have at most {MAX_ITEMS} items"
        )));
    }
    Ok(items)
}
