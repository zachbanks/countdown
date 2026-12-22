//! The checklist endpoints under `/api/v1`. Same token and error shape
//! as the rest of the API.

use super::{ApiError, ApiResult, AppState, Body};
use crate::app::{ChecklistTemplateInput, ChecklistTemplateView};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};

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
