use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::supplier_config::{SupplierConfig, NewSupplierConfig, UpdateSupplierConfig},
    schemas::supplier_configs::{CreateSupplierConfigRequest, UpdateSupplierConfigRequest},
    schemas::common::{PaginationParams, SearchParams},
};

pub async fn create_supplier_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<CreateSupplierConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let new_supplier_config = NewSupplierConfig {
        supplier_id: request.supplier_id,
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let supplier_config = SupplierConfig::create(conn, new_supplier_config)?;

    Ok(HttpResponse::Created().json(supplier_config))
}

pub async fn list_supplier_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    let supplier_configs = if let Some(supplier_id) = search.supplier_id {
        SupplierConfig::find_by_supplier(conn, supplier_id)?
    } else {
        SupplierConfig::find_all(conn, offset, per_page)?
    };

    Ok(HttpResponse::Ok().json(json!({
        "supplier_configs": supplier_configs,
        "page": page,
        "per_page": per_page,
        "total": supplier_configs.len()
    })))
}

pub async fn get_supplier_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    supplier_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let supplier_config = SupplierConfig::find_by_id(conn, supplier_config_id.into_inner())?;

    Ok(HttpResponse::Ok().json(supplier_config))
}

pub async fn update_supplier_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    supplier_config_id: web::Path<Uuid>,
    request: web::Json<UpdateSupplierConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let update_supplier_config = UpdateSupplierConfig {
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let supplier_config = SupplierConfig::update(conn, supplier_config_id.into_inner(), update_supplier_config)?;

    Ok(HttpResponse::Ok().json(supplier_config))
}

pub async fn delete_supplier_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    supplier_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    SupplierConfig::delete(conn, supplier_config_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
}

pub async fn delete_all_supplier_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    supplier_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    SupplierConfig::delete_all_by_supplier(conn, supplier_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
} 