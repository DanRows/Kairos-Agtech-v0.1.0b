use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::product_config::{ProductConfig, NewProductConfig, UpdateProductConfig},
    schemas::product_configs::{CreateProductConfigRequest, UpdateProductConfigRequest},
    schemas::common::{PaginationParams, SearchParams},
};

pub async fn create_product_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<CreateProductConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let new_product_config = NewProductConfig {
        product_id: request.product_id,
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let product_config = ProductConfig::create(conn, new_product_config)?;

    Ok(HttpResponse::Created().json(product_config))
}

pub async fn list_product_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    let product_configs = if let Some(product_id) = search.product_id {
        ProductConfig::find_by_product(conn, product_id)?
    } else {
        ProductConfig::find_all(conn, offset, per_page)?
    };

    Ok(HttpResponse::Ok().json(json!({
        "product_configs": product_configs,
        "page": page,
        "per_page": per_page,
        "total": product_configs.len()
    })))
}

pub async fn get_product_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    product_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let product_config = ProductConfig::find_by_id(conn, product_config_id.into_inner())?;

    Ok(HttpResponse::Ok().json(product_config))
}

pub async fn update_product_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    product_config_id: web::Path<Uuid>,
    request: web::Json<UpdateProductConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let update_product_config = UpdateProductConfig {
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let product_config = ProductConfig::update(conn, product_config_id.into_inner(), update_product_config)?;

    Ok(HttpResponse::Ok().json(product_config))
}

pub async fn delete_product_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    product_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    ProductConfig::delete(conn, product_config_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
}

pub async fn delete_all_product_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    product_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    ProductConfig::delete_all_by_product(conn, product_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
} 