use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::user::User,
    // Apuntar a los DTOs de kairos_common
    kairos_common::{PaginationParams, SearchParams, UpdateUserRequest},
};

pub async fn list_users(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    let users = User::find_all(conn, offset, per_page)?;

    Ok(HttpResponse::Ok().json(json!({
        "users": users,
        "page": page,
        "per_page": per_page,
        "total": users.len()
    })))
}

pub async fn get_user(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    user_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let user = User::find_by_id(conn, user_id.into_inner())?;

    Ok(HttpResponse::Ok().json(user))
}

pub async fn update_user(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    user_id: web::Path<Uuid>,
    request: web::Json<UpdateUserRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    // La conversión se hace automáticamente con .into() gracias al trait `From`
    let user = User::update(conn, user_id.into_inner(), request.into_inner().into())?;

    Ok(HttpResponse::Ok().json(user))
}

pub async fn delete_user(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    user_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    User::delete(conn, user_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
} 