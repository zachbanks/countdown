//! The Checklists tab: checklist templates, each with its own page.

use super::due::due_list;
use super::layout::{error_line, page, text_field};
use super::{AppState, WebResult, rerender};
use crate::app::{AppResult, ChecklistTemplateInput, ChecklistTemplateView};
use axum::Router;
use axum::extract::{Form, Path, State};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use maud::{Markup, html};
use serde::Deserialize;

/// A checklist template form, as typed: items one per line.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct TemplateForm {
    name: String,
    items: String,
}

impl TemplateForm {
    fn from_view(template: &ChecklistTemplateView) -> TemplateForm {
        TemplateForm {
            name: template.name.clone(),
            items: template.items.join("\n"),
        }
    }

    fn into_input(self) -> ChecklistTemplateInput {
        ChecklistTemplateInput {
            name: Some(self.name),
            items: Some(lines(&self.items)),
        }
    }
}

/// A textarea's text, one item per line.
pub fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
}

/// The Checklists tab's routes.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/checklists", get(index))
        .route("/checklists/templates", post(create_template))
        .route("/checklists/templates/new", get(new_template))
        .route(
            "/checklists/templates/{id}",
            get(show_template).post(update_template),
        )
        .route("/checklists/templates/{id}/edit", get(edit_template))
        .route("/checklists/templates/{id}/delete", post(delete_template))
}

fn template_path(id: i64) -> String {
    format!("/checklists/templates/{id}")
}

/// The Checklists tab.
pub async fn index(State(app): State<AppState>) -> WebResult {
    let templates = app.checklist_templates()?;
    let today = app.checklists_due(None, None)?;
    let tomorrow = app.today()?.succ_opt();
    let coming = app.checklists_due(tomorrow, Some(7))?;
    Ok(page(
        "Checklists",
        "/checklists",
        html! {
            div.list-head {
                h1 { "Checklists" }
                a.button href="/checklists/templates/new" { "New Checklist Template" }
            }
            p.help {
                "A checklist template is a list you reuse. Apply it to a countdown, "
                "and that date gets its own copy of the items."
            }
            section.panel {
                h2 { "Due Today" }
                @if today.is_empty() { p.empty { "Nothing due today." } } @else { (due_list(&today)) }
            }
            section.panel {
                h2 { "Coming Up" }
                @if coming.is_empty() {
                    p.empty { "No checklists in the next 7 days." }
                } @else {
                    (due_list(&coming))
                }
            }
            section.panel {
                h2 { "Checklist Templates" }
                @if templates.is_empty() {
                    p.empty { "No checklist templates yet." }
                } @else {
                    ul.checklist-templates {
                        @for t in &templates {
                            li {
                                a href=(template_path(t.id)) { (t.name) }
                                " " span.help { (item_count(t.items.len())) }
                            }
                        }
                    }
                }
            }
        },
    ))
}

fn item_count(n: usize) -> String {
    if n == 1 {
        "1 item".into()
    } else {
        format!("{n} items")
    }
}

/// One checklist template's page.
pub async fn show_template(State(app): State<AppState>, Path(id): Path<i64>) -> WebResult {
    let t = app.checklist_template(id)?;
    let base = template_path(id);
    Ok(page(
        &t.name,
        "/checklists",
        html! {
            section.panel.edit-page {
                a.back href="/checklists" { "← Checklists" }
                h1.entry-title { (t.name) }
                @if t.items.is_empty() {
                    p.empty { "No items yet." }
                } @else {
                    ul.checklist-preview { @for item in &t.items { li { (item) } } }
                }
                div.row.actions {
                    a.button href={ (base) "/edit" } { "Edit" }
                    form method="post" action={ (base) "/delete" }
                        data-confirm={ "Delete the checklist template \"" (t.name)
                            "\"? Checklists made from it keep their items." } {
                        button.danger type="submit" { "Delete" }
                    }
                }
            }
        },
    ))
}

/// The "New Checklist Template" page.
pub async fn new_template() -> Markup {
    form_page(None, &TemplateForm::default(), None)
}

/// Creates a checklist template; it opens on its own page.
pub async fn create_template(
    State(app): State<AppState>,
    Form(form): Form<TemplateForm>,
) -> Response {
    let result = app.create_checklist_template(form.clone().into_input());
    after_save(result, None, &form)
}

/// The edit page, filled from the checklist template.
pub async fn edit_template(State(app): State<AppState>, Path(id): Path<i64>) -> WebResult {
    let t = app.checklist_template(id)?;
    Ok(form_page(Some(&t), &TemplateForm::from_view(&t), None))
}

/// Saves the edit form.
pub async fn update_template(
    State(app): State<AppState>,
    Path(id): Path<i64>,
    Form(form): Form<TemplateForm>,
) -> Response {
    let result = app.update_checklist_template(id, form.clone().into_input());
    let current = app.checklist_template(id).ok();
    after_save(result, current.as_ref(), &form)
}

/// Deletes a checklist template; back to the tab.
pub async fn delete_template(
    State(app): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Redirect, super::WebError> {
    app.delete_checklist_template(id)?;
    Ok(Redirect::to("/checklists"))
}

/// To the template's page, or the form again with the error.
fn after_save(
    result: AppResult<ChecklistTemplateView>,
    current: Option<&ChecklistTemplateView>,
    form: &TemplateForm,
) -> Response {
    match result {
        Ok(t) => Redirect::to(&template_path(t.id)).into_response(),
        Err(err) => rerender(err, |message| Ok(form_page(current, form, Some(message)))),
    }
}

/// The new or edit form. `current` is the template being edited.
fn form_page(
    current: Option<&ChecklistTemplateView>,
    form: &TemplateForm,
    error: Option<&str>,
) -> Markup {
    let (title, action, back) = match current {
        Some(t) => (
            format!("Edit {}", t.name),
            template_path(t.id),
            template_path(t.id),
        ),
        None => (
            "New Checklist Template".to_string(),
            "/checklists/templates".to_string(),
            "/checklists".to_string(),
        ),
    };
    page(
        &title,
        "/checklists",
        html! {
            section.panel.edit-page {
                a.back href=(back) { "← Back" }
                h1.entry-title { (title) }
                (error_line(error))
                form.stack method="post" action=(action) {
                    (text_field("Name", "name", &form.name, "Travel"))
                    label { "Items (One per Line)"
                        textarea name="items" rows="10"
                            placeholder="Passport\nPhone charger" { (form.items) }
                    }
                    div.row.form-buttons {
                        button type="submit" { "Save" kbd { "⌘↵" } }
                        a.button.plain href=(back) { "Cancel" }
                    }
                }
            }
        },
    )
}
