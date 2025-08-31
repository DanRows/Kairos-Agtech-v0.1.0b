use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::stats::{Stats, NewStats, UpdateStats},
    schemas::stats::{CreateStatsRequest, UpdateStatsRequest},
    schemas::common::{PaginationParams, SearchParams},
};

pub async fn create_stats(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<CreateStatsRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let new_stats = NewStats {
        user_id: request.user_id,
        stats_type: request.stats_type,
        title: request.title.clone(),
        description: request.description.clone(),
        data: request.data.clone(),
        metadata: request.metadata.clone(),
    };

    let stats = Stats::create(conn, new_stats)?;

    Ok(HttpResponse::Created().json(stats))
}

pub async fn list_stats(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    let stats = if let Some(user_id) = search.user_id {
        Stats::find_by_user(conn, user_id)?
    } else {
        Stats::find_all(conn, offset, per_page)?
    };

    Ok(HttpResponse::Ok().json(json!({
        "stats": stats,
        "page": page,
        "per_page": per_page,
        "total": stats.len()
    })))
}

pub async fn get_stats(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    stats_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let stats = Stats::find_by_id(conn, stats_id.into_inner())?;

    Ok(HttpResponse::Ok().json(stats))
}

pub async fn update_stats(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    stats_id: web::Path<Uuid>,
    request: web::Json<UpdateStatsRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let update_stats = UpdateStats {
        stats_type: request.stats_type,
        title: request.title.clone(),
        description: request.description.clone(),
        data: request.data.clone(),
        metadata: request.metadata.clone(),
    };

    let stats = Stats::update(conn, stats_id.into_inner(), update_stats)?;

    Ok(HttpResponse::Ok().json(stats))
}

pub async fn delete_stats(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    stats_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    Stats::delete(conn, stats_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
} 