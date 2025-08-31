use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::shelf_config::{ShelfConfig, NewShelfConfig, UpdateShelfConfig},
    schemas::shelf_configs::{CreateShelfConfigRequest, UpdateShelfConfigRequest},
    schemas::common::{PaginationParams, SearchParams},
};

pub async fn create_shelf_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<CreateShelfConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let new_shelf_config = NewShelfConfig {
        shelf_id: request.shelf_id,
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let shelf_config = ShelfConfig::create(conn, new_shelf_config)?;

    Ok(HttpResponse::Created().json(shelf_config))
}

pub async fn list_shelf_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    let shelf_configs = if let Some(shelf_id) = search.shelf_id {
        ShelfConfig::find_by_shelf(conn, shelf_id)?
    } else {
        ShelfConfig::find_all(conn, offset, per_page)?
    };

    Ok(HttpResponse::Ok().json(json!({
        "shelf_configs": shelf_configs,
        "page": page,
        "per_page": per_page,
        "total": shelf_configs.len()
    })))
}

pub async fn get_shelf_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    shelf_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let shelf_config = ShelfConfig::find_by_id(conn, shelf_config_id.into_inner())?;

    Ok(HttpResponse::Ok().json(shelf_config))
}

pub async fn update_shelf_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    shelf_config_id: web::Path<Uuid>,
    request: web::Json<UpdateShelfConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let update_shelf_config = UpdateShelfConfig {
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let shelf_config = ShelfConfig::update(conn, shelf_config_id.into_inner(), update_shelf_config)?;

    Ok(HttpResponse::Ok().json(shelf_config))
}

pub async fn delete_shelf_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    shelf_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    ShelfConfig::delete(conn, shelf_config_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
}

pub async fn delete_all_shelf_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    shelf_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    ShelfConfig::delete_all_by_shelf(conn, shelf_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
} 