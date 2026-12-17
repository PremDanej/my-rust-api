use crate::{
    AppState,
    error::AppError,
    models::item::{CreateItemReq, Item, ItemResponse},
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

pub async fn find_all(State(state): State<AppState>) -> Result<Json<ItemResponse>, AppError> {
    let items = state.item_repo.find_all().await?;
    let response = ItemResponse { data: items };
    Ok(Json(response))
}

pub async fn find_by_id(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Item>, AppError> {
    if id.is_negative() {
        return Err(AppError::BadRequest("Id can't be negetive".into()));
    }
    if id == 0 {
        return Err(AppError::BadRequest(
            "Item doesn't exist at 0'th index".into(),
        ));
    }
    let item = state.item_repo.find_by_id(id).await?;
    Ok(Json(item))
}

pub async fn create_item(
    State(state): State<AppState>,
    Json(payload): Json<CreateItemReq>,
) -> Result<(StatusCode, Json<Item>), AppError> {
    let name = payload.name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest(("Item can't be empty").into()));
    }
    let item = state.item_repo.create_item(name).await?;
    Ok((StatusCode::CREATED, Json(item)))
}

pub async fn update_item(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<CreateItemReq>,
) -> Result<(StatusCode, Json<Item>), AppError> {
    let name = payload.name.trim();
    if id.is_negative() && name.is_empty() {
        return Err(AppError::BadRequest("Data can't be empty!".into()));
    }
    let item = state.item_repo.update_item(id, name).await?;
    Ok((StatusCode::OK, Json(item)))
}

pub async fn delete_item(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<(StatusCode, String), AppError> {
    let deleted = state.item_repo.delete_item(id).await?;
    if deleted == 0 {
        return Err(AppError::NotFound);
    }
    Ok((StatusCode::OK, "Record deleted successfully".to_string()))
}
