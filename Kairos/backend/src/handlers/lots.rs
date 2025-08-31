use actix_web::{web, HttpResponse, Responder};
use uuid::Uuid;
use crate::{
    models::{lot::Lot, producer::Producer},
    errors::AppError
};
use kairos_common::{CreateLotRequest, UpdateLotRequest, LotQuery};
use crate::database::DbPool;

pub async fn create_lot(
    pool: web::Data<DbPool>,
    producer: web::ReqData<Producer>, // Obtener el productor autenticado
    request: web::Json<CreateLotRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = &mut pool.get()?;
    let producer_id = producer.into_inner().id;

    let lot = Lot::create(conn, producer_id, request.into_inner())?;
    
    Ok(HttpResponse::Created().json(lot))
}

pub async fn list_lots(
    pool: web::Data<DbPool>,
    producer: web::ReqData<Producer>,
    query: web::Query<LotQuery>,
) -> impl Responder {
    let conn = &mut pool.get().unwrap();
    let producer_id = producer.into_inner().id;
    match Lot::find_by_producer_query(conn, producer_id, query.into_inner()) {
        Ok((lots, total)) => HttpResponse::Ok().json(serde_json::json!({
            "data": lots,
            "total": total
        })),
        Err(e) => HttpResponse::InternalServerError().json(e.to_string()),
    }
}

pub async fn get_lot(
    pool: web::Data<DbPool>,
    id: web::Path<Uuid>,
) -> impl Responder {
    let conn = &mut pool.get().unwrap();

    match Lot::find_by_id(conn, id.into_inner()) {
        Ok(lot) => HttpResponse::Ok().json(lot),
        Err(e) => HttpResponse::NotFound().json(e.to_string()),
    }
}

pub async fn update_lot(
    pool: web::Data<DbPool>,
    id: web::Path<Uuid>,
    request: web::Json<UpdateLotRequest>,
) -> impl Responder {
    let conn = &mut pool.get().unwrap();

    match Lot::update(conn, id.into_inner(), request.into_inner().into()) {
        Ok(lot) => HttpResponse::Ok().json(lot),
        Err(e) => HttpResponse::InternalServerError().json(e.to_string()),
    }
}

pub async fn delete_lot(
    pool: web::Data<DbPool>,
    id: web::Path<Uuid>,
) -> impl Responder {
    let conn = &mut pool.get().unwrap();

    match Lot::delete(conn, id.into_inner()) {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(e) => HttpResponse::InternalServerError().json(e.to_string()),
    }
} 