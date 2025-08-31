use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::role::{Role, NewRole, UpdateRole},
    schemas::roles::{CreateRoleRequest, UpdateRoleRequest},
    schemas::common::{PaginationParams, SearchParams},
};

pub async fn create_role(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<CreateRoleRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let new_role = NewRole {
        name: request.name.clone(),
        description: request.description.clone(),
        permissions: request.permissions.clone(),
        metadata: request.metadata.clone(),
    };

    let role = Role::create(conn, new_role)?;

    Ok(HttpResponse::Created().json(role))
}

pub async fn list_roles(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    let roles = Role::find_all(conn, offset, per_page)?;

    Ok(HttpResponse::Ok().json(json!({
        "roles": roles,
        "page": page,
        "per_page": per_page,
        "total": roles.len()
    })))
}

pub async fn get_role(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    role_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let role = Role::find_by_id(conn, role_id.into_inner())?;

    Ok(HttpResponse::Ok().json(role))
}

pub async fn update_role(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    role_id: web::Path<Uuid>,
    request: web::Json<UpdateRoleRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let update_role = UpdateRole {
        name: request.name.clone(),
        description: request.description.clone(),
        permissions: request.permissions.clone(),
        metadata: request.metadata.clone(),
    };

    let role = Role::update(conn, role_id.into_inner(), update_role)?;

    Ok(HttpResponse::Ok().json(role))
}

pub async fn delete_role(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    role_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    Role::delete(conn, role_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
} 