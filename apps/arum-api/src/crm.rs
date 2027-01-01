use super::{scope, ApiError, PageQuery, ResultJson, Shared};
use arum_persistence::{
    crm::{ConvertOpportunity, CreateOpportunity},
    Principal,
};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Extension, Json,
};
use serde_json::{json, Value};

pub(super) async fn list(
    State(app): State<Shared>,
    Extension(principal): Extension<Principal>,
    Path((tenant, company)): Path<(i64, i64)>,
    Query(query): Query<PageQuery>,
) -> ResultJson {
    let page = app
        .store
        .crm_opportunities(
            principal,
            scope(tenant, company)?,
            query.after.unwrap_or(0),
            query.limit.unwrap_or(25),
        )
        .await?;
    Ok(Json(json!(page)))
}

pub(super) async fn create(
    State(app): State<Shared>,
    Extension(principal): Extension<Principal>,
    Path((tenant, company)): Path<(i64, i64)>,
    Json(input): Json<CreateOpportunity>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let opportunity = app
        .store
        .crm_create(principal, scope(tenant, company)?, input)
        .await?;
    Ok((StatusCode::CREATED, Json(json!(opportunity))))
}

pub(super) async fn convert(
    State(app): State<Shared>,
    Extension(principal): Extension<Principal>,
    Path((tenant, company, id)): Path<(i64, i64, i64)>,
    Json(input): Json<ConvertOpportunity>,
) -> ResultJson {
    let opportunity = app
        .store
        .crm_convert(principal, scope(tenant, company)?, id, input)
        .await?;
    Ok(Json(json!(opportunity)))
}
