use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::zone_config::{ZoneConfig, NewZoneConfig, UpdateZoneConfig},
    schemas::zone_configs::{CreateZoneConfigRequest, UpdateZoneConfigRequest},
    schemas::common::{PaginationParams, SearchParams},
};

pub async fn create_zone_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<CreateZoneConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let new_zone_config = NewZoneConfig {
        zone_id: request.zone_id,
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let zone_config = ZoneConfig::create(conn, new_zone_config)?;

    Ok(HttpResponse::Created().json(zone_config))
}

pub async fn list_zone_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    let zone_configs = if let Some(zone_id) = search.zone_id {
        ZoneConfig::find_by_zone(conn, zone_id)?
    } else {
        ZoneConfig::find_all(conn, offset, per_page)?
    };

    Ok(HttpResponse::Ok().json(json!({
        "zone_configs": zone_configs,
        "page": page,
        "per_page": per_page,
        "total": zone_configs.len()
    })))
}

pub async fn get_zone_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    zone_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let zone_config = ZoneConfig::find_by_id(conn, zone_config_id.into_inner())?;

    Ok(HttpResponse::Ok().json(zone_config))
}

pub async fn update_zone_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    zone_config_id: web::Path<Uuid>,
    request: web::Json<UpdateZoneConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let update_zone_config = UpdateZoneConfig {
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let zone_config = ZoneConfig::update(conn, zone_config_id.into_inner(), update_zone_config)?;

    Ok(HttpResponse::Ok().json(zone_config))
}

pub async fn delete_zone_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    zone_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    ZoneConfig::delete(conn, zone_config_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
}

pub async fn delete_all_zone_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    zone_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    ZoneConfig::delete_all_by_zone(conn, zone_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
} 