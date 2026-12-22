//! The checklist endpoints under `/api/v1`. Same token and error shape
//! as the rest of the API.

use super::{ApiError, ApiResult, AppState, Body};
use crate::app::{
    AppError, ChecklistItemInput, ChecklistItemPatch, ChecklistTemplateInput,
    ChecklistTemplateView, ChecklistView, DueChecklist,
};
use axum::extract::Query;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use chrono::NaiveDate;
use serde::Deserialize;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/checklists/templates",
            get(list_templates).post(create_template),
        )
        .route(
            "/checklists/templates/{id}",
            get(get_template)
                .patch(update_template)
                .delete(delete_template),
        )
        .route(
            "/entries/{id}/checklist",
            get(get_checklist).put(replace_checklist),
        )
        .route("/checklists/due", get(due))
        .route("/entries/{id}/checklist/apply", post(apply_template))
        .route("/entries/{id}/checklist/items/{item}", patch(update_item))
}

async fn list_templates(State(app): State<AppState>) -> ApiResult<Vec<ChecklistTemplateView>> {
    Ok(Json(app.checklist_templates()?))
}

async fn get_template(
    State(app): State<AppState>,
    Path(id): Path<i64>,
) -> ApiResult<ChecklistTemplateView> {
    Ok(Json(app.checklist_template(id)?))
}

async fn create_template(
    State(app): State<AppState>,
    Body(input): Body<ChecklistTemplateInput>,
) -> Result<(StatusCode, Json<ChecklistTemplateView>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(app.create_checklist_template(input)?),
    ))
}

async fn update_template(
    State(app): State<AppState>,
    Path(id): Path<i64>,
    Body(input): Body<ChecklistTemplateInput>,
) -> ApiResult<ChecklistTemplateView> {
    Ok(Json(app.update_checklist_template(id, input)?))
}

async fn delete_template(
    State(app): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    app.delete_checklist_template(id)?;
    Ok(StatusCode::NO_CONTENT)
}

/// An entry's current checklist; 404 when it has no items.
async fn get_checklist(
    State(app): State<AppState>,
    Path(id): Path<i64>,
) -> ApiResult<ChecklistView> {
    let checklist = app.entry_checklist(id)?;
    if checklist.total == 0 {
        return Err(AppError::not_found("checklist").into());
    }
    Ok(Json(checklist))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReplaceInput {
    items: Vec<ChecklistItemInput>,
}

async fn replace_checklist(
    State(app): State<AppState>,
    Path(id): Path<i64>,
    Body(input): Body<ReplaceInput>,
) -> ApiResult<ChecklistView> {
    Ok(Json(app.replace_checklist(id, input.items)?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ApplyInput {
    template_id: i64,
}

async fn apply_template(
    State(app): State<AppState>,
    Path(id): Path<i64>,
    Body(input): Body<ApplyInput>,
) -> ApiResult<ChecklistView> {
    Ok(Json(app.apply_checklist_template(id, input.template_id)?))
}

async fn update_item(
    State(app): State<AppState>,
    Path((id, item)): Path<(i64, i64)>,
    Body(patch): Body<ChecklistItemPatch>,
) -> ApiResult<ChecklistView> {
    Ok(Json(app.update_checklist_item(id, item, patch)?))
}

#[derive(Deserialize)]
struct DueQuery {
    /// YYYY-MM-DD; default today in the home zone.
    date: Option<String>,
    days: Option<u32>,
}

/// Checklists due from `date` for `days` days.
async fn due(
    State(app): State<AppState>,
    Query(q): Query<DueQuery>,
) -> ApiResult<Vec<DueChecklist>> {
    let date = q
        .date
        .map(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d"))
        .transpose()
        .map_err(|_| AppError::invalid("date must be YYYY-MM-DD"))?;
    Ok(Json(app.checklists_due(date, q.days)?))
}
