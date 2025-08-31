use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::warehouse_config::{WarehouseConfig, NewWarehouseConfig, UpdateWarehouseConfig},
    schemas::warehouse_configs::{CreateWarehouseConfigRequest, UpdateWarehouseConfigRequest},
    schemas::common::{PaginationParams, SearchParams},
};

pub async fn create_warehouse_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<CreateWarehouseConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let new_warehouse_config = NewWarehouseConfig {
        warehouse_id: request.warehouse_id,
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let warehouse_config = WarehouseConfig::create(conn, new_warehouse_config)?;

    Ok(HttpResponse::Created().json(warehouse_config))
}

pub async fn list_warehouse_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    let warehouse_configs = if let Some(warehouse_id) = search.warehouse_id {
        WarehouseConfig::find_by_warehouse(conn, warehouse_id)?
    } else {
        WarehouseConfig::find_all(conn, offset, per_page)?
    };

    Ok(HttpResponse::Ok().json(json!({
        "warehouse_configs": warehouse_configs,
        "page": page,
        "per_page": per_page,
        "total": warehouse_configs.len()
    })))
}

pub async fn get_warehouse_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    warehouse_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let warehouse_config = WarehouseConfig::find_by_id(conn, warehouse_config_id.into_inner())?;

    Ok(HttpResponse::Ok().json(warehouse_config))
}

pub async fn update_warehouse_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    warehouse_config_id: web::Path<Uuid>,
    request: web::Json<UpdateWarehouseConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let update_warehouse_config = UpdateWarehouseConfig {
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let warehouse_config = WarehouseConfig::update(conn, warehouse_config_id.into_inner(), update_warehouse_config)?;

    Ok(HttpResponse::Ok().json(warehouse_config))
}

pub async fn delete_warehouse_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    warehouse_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    WarehouseConfig::delete(conn, warehouse_config_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
}

pub async fn delete_all_warehouse_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    warehouse_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    WarehouseConfig::delete_all_by_warehouse(conn, warehouse_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
} 