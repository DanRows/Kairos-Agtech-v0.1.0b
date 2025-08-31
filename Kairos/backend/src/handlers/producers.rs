use actix_web::{web, HttpResponse};
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    database::DbPool,
    errors::AppError,
    models::producer::Producer,
};
use kairos_common::{PaginationParams, SearchParams, UpdateProducerRequest, RegisterProducerRequest};

#[allow(dead_code)]
pub async fn list_producers(
    pool: web::Data<DbPool>,
    _config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    _search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);

    let (producers, total) = Producer::find_all(conn, page, per_page)?;

    Ok(HttpResponse::Ok().json(json!({
        "producers": producers,
        "page": page,
        "per_page": per_page,
        "total": total
    })))
}

#[allow(dead_code)]
pub async fn get_producer(
    pool: web::Data<DbPool>,
    _config: web::Data<AppConfig>,
    producer_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let producer = Producer::find_by_id(conn, producer_id.into_inner())?;

    Ok(HttpResponse::Ok().json(producer))
}

#[allow(dead_code)]
pub async fn update_producer(
    pool: web::Data<DbPool>,
    _config: web::Data<AppConfig>,
    producer_id: web::Path<Uuid>,
    request: web::Json<UpdateProducerRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    // La conversión se hace automáticamente con .into() gracias al trait `From`
    let producer = Producer::update(conn, producer_id.into_inner(), request.into_inner().into())?;

    Ok(HttpResponse::Ok().json(producer))
}

#[allow(dead_code)]
pub async fn delete_producer(
    pool: web::Data<DbPool>,
    _config: web::Data<AppConfig>,
    producer_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    Producer::delete(conn, producer_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
}

#[allow(dead_code)]
pub async fn create_producer(
    pool: web::Data<DbPool>,
    _config: web::Data<AppConfig>,
    request: web::Json<RegisterProducerRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let producer = Producer::create(conn, request.into_inner())?;

    Ok(HttpResponse::Created().json(producer))
} 