//! An entry's checklist page (`/entries/{id}/checklist`), its edit page,
//! and the Checklist panel on the entry page.

use super::layout::{error_line, page, when};
use super::{AppState, WebError, WebResult, rerender};
use crate::app::{App, AppResult, ChecklistItemInput, ChecklistItemPatch, ChecklistView};
use crate::view::EntryView;
use axum::Router;
use axum::extract::{Form, Path, State};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use maud::{Markup, html};
use serde::Deserialize;

/// The routes. Static segments win over `/entries/{id}/{action}`.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/entries/{id}/checklist", get(show).post(save))
        .route("/entries/{id}/checklist/edit", get(edit))
        .route("/entries/{id}/checklist/apply", post(apply))
        .route("/entries/{id}/checklist/items", post(add))
        .route("/entries/{id}/checklist/items/{item}", post(set_done))
}

fn path(id: i64) -> String {
    format!("/entries/{id}/checklist")
}

/// The checklist page.
pub async fn show(State(app): State<AppState>, Path(id): Path<i64>) -> WebResult {
    Ok(checklist_page(&app, id, None)?)
}

fn checklist_page(app: &App, id: i64, error: Option<&str>) -> AppResult<Markup> {
    let entry = app.entry(id)?;
    let list = app.entry_checklist(id)?;
    let templates = app.checklist_templates()?;
    Ok(page(
        &format!("Checklist · {}", entry.title),
        "/",
        html! {
            section.panel.edit-page.checklist-page {
                a.back href={ "/entries/" (id) } { "← " (entry.title) }
                h1.entry-title { "Checklist" }
                div.when { (entry.title) " · " (when(&entry.target)) }
                (error_line(error))
                p.checklist-count { (count_text(&list)) }
                (last_time(&list))
                ul.checklist {
                    @for item in &list.items {
                        li {
                            form method="post" action={ (path(id)) "/items/" (item.id) } {
                                input type="hidden" name="done" value=(if item.done { "0" } else { "1" });
                                button.tick.done[item.done] type="submit" aria-pressed=(item.done) {
                                    span.box aria-hidden="true" { @if item.done { "✓" } }
                                    span.text { (item.text) }
                                    @if let Some(t) = &item.template { span.from { "from " (t) } }
                                }
                            }
                        }
                    }
                }
                form.row.checklist-add method="post" action={ (path(id)) "/items" } {
                    input type="text" name="text" placeholder="Add an item" aria-label="New Item"
                        autocomplete="off" required;
                    button type="submit" { "Add" }
                }
                @if templates.is_empty() {
                    p.help { a href="/checklists/templates/new" { "Make a checklist template" }
                        " to reuse a list." }
                } @else {
                    form.row.checklist-add method="post" action={ (path(id)) "/apply" } {
                        select name="template_id" aria-label="Checklist Template" {
                            @for t in &templates { option value=(t.id) { (t.name) } }
                        }
                        button.plain type="submit" { "Apply Checklist Template" }
                    }
                }
                div.row.actions { a.button.plain href={ (path(id)) "/edit" } { "Edit Items" } }
            }
        },
    ))
}

/// "2 of 6 done", "All 6 done", or "No items yet."
pub fn count_text(list: &ChecklistView) -> String {
    match (list.total, list.complete) {
        (0, _) => "No items yet.".into(),
        (n, true) => format!("✓ All {n} done"),
        (n, false) => format!("{} of {n} done", list.done),
    }
}

/// "Last time: 5 of 6 done", from the last earlier occurrence.
fn last_time(list: &ChecklistView) -> Markup {
    html! {
        @if let Some(last) = &list.last_time {
            p.help { "Last time: " (last.done) " of " (last.total) " done" }
        }
    }
}

/// The Checklist panel on the entry page: count, first items, link.
pub fn panel(entry: &EntryView, list: &ChecklistView) -> Markup {
    let href = path(entry.id);
    html! {
        h2.section-label { "Checklist" }
        @if list.total == 0 {
            p.empty { "No checklist yet." }
            a.button.plain href=(href) { "Add a Checklist" }
        } @else {
            p.checklist-count { (count_text(list)) }
            (last_time(list))
            ul.checklist-preview {
                @for item in list.items.iter().take(5) {
                    li.done[item.done] { @if item.done { "✓ " } (item.text) }
                }
                @if list.total > 5 { li.help { "and " (list.total - 5) " more" } }
            }
            a.button.plain href=(href) { "Open Checklist" }
        }
    }
}

#[derive(Deserialize)]
pub struct ApplyForm {
    template_id: i64,
}

pub async fn apply(
    State(app): State<AppState>,
    Path(id): Path<i64>,
    Form(form): Form<ApplyForm>,
) -> Response {
    after(&app, id, app.apply_checklist_template(id, form.template_id))
}

#[derive(Deserialize)]
pub struct AddForm {
    #[serde(default)]
    text: String,
}

pub async fn add(
    State(app): State<AppState>,
    Path(id): Path<i64>,
    Form(form): Form<AddForm>,
) -> Response {
    after(&app, id, app.add_checklist_item(id, &form.text))
}

#[derive(Deserialize)]
pub struct DoneForm {
    done: u8,
}

/// Sets an item done (`done=1`) or not done (`done=0`); never toggles.
pub async fn set_done(
    State(app): State<AppState>,
    Path((id, item)): Path<(i64, i64)>,
    Form(form): Form<DoneForm>,
) -> Response {
    let patch = ChecklistItemPatch {
        done: Some(form.done == 1),
        text: None,
    };
    after(&app, id, app.update_checklist_item(id, item, patch))
}

/// Back to the checklist page, or the page again with the error.
fn after(app: &App, id: i64, result: AppResult<ChecklistView>) -> Response {
    match result {
        Ok(_) => Redirect::to(&path(id)).into_response(),
        Err(err) => rerender(err, |message| checklist_page(app, id, Some(message))),
    }
}

/// The edit page: the items, one per line.
pub async fn edit(State(app): State<AppState>, Path(id): Path<i64>) -> WebResult {
    let list = app.entry_checklist(id)?;
    let text = list
        .items
        .iter()
        .map(|i| i.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    Ok(edit_page(&app, id, &text, None)?)
}

fn edit_page(app: &App, id: i64, text: &str, error: Option<&str>) -> AppResult<Markup> {
    let entry = app.entry(id)?;
    let back = path(id);
    Ok(page(
        &format!("Edit Checklist · {}", entry.title),
        "/",
        html! {
            section.panel.edit-page {
                a.back href=(back) { "← Checklist" }
                h1.entry-title { "Edit Checklist" }
                p.help { "One item per line. Kept lines keep their tick; a changed line starts unticked." }
                (error_line(error))
                form.stack method="post" action=(back) {
                    label { "Items (One per Line)"
                        textarea name="items" rows="12" { (text) }
                    }
                    div.row.form-buttons {
                        button type="submit" { "Save" kbd { "⌘↵" } }
                        a.button.plain href=(back) { "Cancel" }
                    }
                }
            }
        },
    ))
}

#[derive(Deserialize)]
pub struct EditForm {
    #[serde(default)]
    items: String,
}

/// Saves the edit page. A line that matches an item's text exactly keeps
/// that item (and its tick).
pub async fn save(
    State(app): State<AppState>,
    Path(id): Path<i64>,
    Form(form): Form<EditForm>,
) -> Result<Response, WebError> {
    let current = app.entry_checklist(id)?;
    let mut unused: Vec<_> = current.items.iter().collect();
    let items = form
        .items
        .lines()
        .map(|line| {
            let kept = unused.iter().position(|i| i.text == line.trim());
            ChecklistItemInput {
                id: kept.map(|n| unused.remove(n).id),
                text: line.to_string(),
            }
        })
        .collect();
    Ok(match app.replace_checklist(id, items) {
        Ok(_) => Redirect::to(&path(id)).into_response(),
        Err(err) => rerender(err, |message| {
            edit_page(&app, id, &form.items, Some(message))
        }),
    })
}
