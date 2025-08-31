use actix_web::{web, HttpResponse, Responder};
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::DbPool,
    error::AppError,
    models::report::{Report, NewReport, UpdateReport},
    schemas::reports::{CreateReportRequest, UpdateReportRequest},
    schemas::common::{PaginationParams, SearchParams},
};

pub async fn create_report(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    request: web::Json<CreateReportRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let new_report = NewReport {
        user_id: request.user_id,
        report_type: request.report_type,
        title: request.title.clone(),
        description: request.description.clone(),
        status: request.status,
        metadata: request.metadata.clone(),
    };

    let report = Report::create(conn, new_report)?;

    Ok(HttpResponse::Created().json(report))
}

pub async fn list_reports(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    pagination: web::Query<PaginationParams>,
    search: web::Query<SearchParams>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);
    let offset = (page - 1) * per_page;

    let reports = if let Some(user_id) = search.user_id {
        Report::find_by_user(conn, user_id)?
    } else {
        Report::find_all(conn, offset, per_page)?
    };

    Ok(HttpResponse::Ok().json(json!({
        "reports": reports,
        "page": page,
        "per_page": per_page,
        "total": reports.len()
    })))
}

pub async fn get_report(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    report_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let report = Report::find_by_id(conn, report_id.into_inner())?;

    Ok(HttpResponse::Ok().json(report))
}

pub async fn update_report(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    report_id: web::Path<Uuid>,
    request: web::Json<UpdateReportRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    let update_report = UpdateReport {
        report_type: request.report_type,
        title: request.title.clone(),
        description: request.description.clone(),
        status: request.status,
        metadata: request.metadata.clone(),
    };

    let report = Report::update(conn, report_id.into_inner(), update_report)?;

    Ok(HttpResponse::Ok().json(report))
}

pub async fn delete_report(
    pool: web::Data<DbPool>,
    config: web::Data<AppConfig>,
    report_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;

    Report::delete(conn, report_id.into_inner())?;

    Ok(HttpResponse::NoContent().finish())
} 