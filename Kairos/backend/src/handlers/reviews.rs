use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::review::{Review, NewReview, UpdateReview},
    schemas::reviews::{CreateReviewRequest, UpdateReviewRequest},
    schemas::common::{PaginationParams, SearchParams},
};

pub async fn create_review(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<CreateReviewRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let new_review = NewReview {
        user_id: request.user_id,
        lot_id: request.lot_id,
        rating: request.rating,
        comment: request.comment.clone(),
        metadata: request.metadata.clone(),
    };

    let review = Review::create(conn, new_review)?;

    Ok(HttpResponse::Created().json(review))
}

pub async fn list_reviews(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    let reviews = if let Some(lot_id) = search.lot_id {
        Review::find_by_lot(conn, lot_id)?
    } else if let Some(user_id) = search.user_id {
        Review::find_by_user(conn, user_id)?
    } else {
        Review::find_all(conn, offset, per_page)?
    };

    Ok(HttpResponse::Ok().json(json!({
        "reviews": reviews,
        "page": page,
        "per_page": per_page,
        "total": reviews.len()
    })))
}

pub async fn get_review(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    review_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let review = Review::find_by_id(conn, review_id.into_inner())?;

    Ok(HttpResponse::Ok().json(review))
}

pub async fn update_review(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    review_id: web::Path<Uuid>,
    request: web::Json<UpdateReviewRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let update_review = UpdateReview {
        rating: request.rating,
        comment: request.comment.clone(),
        metadata: request.metadata.clone(),
    };

    let review = Review::update(conn, review_id.into_inner(), update_review)?;

    Ok(HttpResponse::Ok().json(review))
}

pub async fn delete_review(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    review_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    Review::delete(conn, review_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
} 