use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::user_config::{UserConfig, NewUserConfig, UpdateUserConfig},
    schemas::user_configs::{CreateUserConfigRequest, UpdateUserConfigRequest},
    schemas::common::{PaginationParams, SearchParams},
};

pub async fn create_user_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<CreateUserConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let new_user_config = NewUserConfig {
        user_id: request.user_id,
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let user_config = UserConfig::create(conn, new_user_config)?;

    Ok(HttpResponse::Created().json(user_config))
}

pub async fn list_user_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    let user_configs = if let Some(user_id) = search.user_id {
        UserConfig::find_by_user(conn, user_id)?
    } else {
        UserConfig::find_all(conn, offset, per_page)?
    };

    Ok(HttpResponse::Ok().json(json!({
        "user_configs": user_configs,
        "page": page,
        "per_page": per_page,
        "total": user_configs.len()
    })))
}

pub async fn get_user_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    user_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let user_config = UserConfig::find_by_id(conn, user_config_id.into_inner())?;

    Ok(HttpResponse::Ok().json(user_config))
}

pub async fn update_user_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    user_config_id: web::Path<Uuid>,
    request: web::Json<UpdateUserConfigRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let update_user_config = UpdateUserConfig {
        config_type: request.config_type,
        key: request.key.clone(),
        value: request.value.clone(),
        metadata: request.metadata.clone(),
    };

    let user_config = UserConfig::update(conn, user_config_id.into_inner(), update_user_config)?;

    Ok(HttpResponse::Ok().json(user_config))
}

pub async fn delete_user_config(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    user_config_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    UserConfig::delete(conn, user_config_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
}

pub async fn delete_all_user_configs(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    user_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    UserConfig::delete_all_by_user(conn, user_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
} 