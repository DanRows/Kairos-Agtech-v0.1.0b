use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::session::{Session, NewSession, UpdateSession},
    schemas::sessions::{CreateSessionRequest, UpdateSessionRequest},
    schemas::common::{PaginationParams, SearchParams},
};

pub async fn create_session(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<CreateSessionRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let new_session = NewSession {
        user_id: request.user_id,
        token: request.token.clone(),
        expires_at: request.expires_at,
        metadata: request.metadata.clone(),
    };

    let session = Session::create(conn, new_session)?;

    Ok(HttpResponse::Created().json(session))
}

pub async fn list_sessions(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    let sessions = if let Some(user_id) = search.user_id {
        Session::find_by_user(conn, user_id)?
    } else {
        Session::find_all(conn, offset, per_page)?
    };

    Ok(HttpResponse::Ok().json(json!({
        "sessions": sessions,
        "page": page,
        "per_page": per_page,
        "total": sessions.len()
    })))
}

pub async fn get_session(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    session_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let session = Session::find_by_id(conn, session_id.into_inner())?;

    Ok(HttpResponse::Ok().json(session))
}

pub async fn update_session(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    session_id: web::Path<Uuid>,
    request: web::Json<UpdateSessionRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let update_session = UpdateSession {
        token: request.token.clone(),
        expires_at: request.expires_at,
        metadata: request.metadata.clone(),
    };

    let session = Session::update(conn, session_id.into_inner(), update_session)?;

    Ok(HttpResponse::Ok().json(session))
}

pub async fn delete_session(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    session_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    Session::delete(conn, session_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
}

pub async fn delete_all_sessions(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    user_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    Session::delete_all_by_user(conn, user_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
} 