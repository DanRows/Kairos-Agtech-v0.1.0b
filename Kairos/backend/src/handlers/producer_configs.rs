use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::producer_config::{ProducerConfig, NewProducerConfig, UpdateProducerConfig},
    schemas::producer_configs::{CreateProducerConfigRequest, UpdateProducerConfigRequest},
    schemas::common::{PaginationParams, SearchParams},
};

pub async fn create_producer_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<CreateProducerConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let new_producer_config = NewProducerConfig {
        producer_id: request.producer_id,
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let producer_config = ProducerConfig::create(conn, new_producer_config)?;

    Ok(HttpResponse::Created().json(producer_config))
}

pub async fn list_producer_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    let producer_configs = if let Some(producer_id) = search.producer_id {
        ProducerConfig::find_by_producer(conn, producer_id)?
    } else {
        ProducerConfig::find_all(conn, offset, per_page)?
    };

    Ok(HttpResponse::Ok().json(json!({
        "producer_configs": producer_configs,
        "page": page,
        "per_page": per_page,
        "total": producer_configs.len()
    })))
}

pub async fn get_producer_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    producer_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let producer_config = ProducerConfig::find_by_id(conn, producer_config_id.into_inner())?;

    Ok(HttpResponse::Ok().json(producer_config))
}

pub async fn update_producer_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    producer_config_id: web::Path<Uuid>,
    request: web::Json<UpdateProducerConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let update_producer_config = UpdateProducerConfig {
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let producer_config = ProducerConfig::update(conn, producer_config_id.into_inner(), update_producer_config)?;

    Ok(HttpResponse::Ok().json(producer_config))
}

pub async fn delete_producer_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    producer_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    ProducerConfig::delete(conn, producer_config_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
}

pub async fn delete_all_producer_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    producer_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    ProducerConfig::delete_all_by_producer(conn, producer_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
} 