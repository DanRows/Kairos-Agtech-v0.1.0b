use actix_web::{web, HttpResponse};
use uuid::Uuid;
use crate::{
    models::event::Event,
    errors::AppError,
    database::DbPool
};
// Apuntar a los DTOs de kairos_common en lugar de los schemas internos
use kairos_common::{CreateEventRequest, UpdateEventRequest};


pub async fn create_event(
    pool: web::Data<DbPool>,
    path: web::Path<Uuid>, // Extraer el lot_id de la ruta
    request: web::Json<CreateEventRequest>,
) -> Result<HttpResponse, AppError> {
    let lot_id = path.into_inner();
    let mut conn = pool.get()?;

    let event = Event::create(&mut conn, lot_id, request.into_inner())?;
    Ok(HttpResponse::Created().json(event))
}

pub async fn get_event(
    pool: web::Data<DbPool>,
    path: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, AppError> {
    let (lot_id, event_id) = path.into_inner();
    let conn = &mut pool.get()?;

    let event = Event::find_by_id(conn, event_id)?;

    if event.lot_id != lot_id {
        return Err(AppError::NotFound("Event not found for this lot".to_string()));
    }

    Ok(HttpResponse::Ok().json(event))
}

pub async fn update_event(
    pool: web::Data<DbPool>,
    path: web::Path<(Uuid, Uuid)>,
    request: web::Json<UpdateEventRequest>,
) -> Result<HttpResponse, AppError> {
    let (lot_id, event_id) = path.into_inner();
    let mut conn = pool.get()?;

    let event = Event::find_by_id(&mut conn, event_id)?;

    if event.lot_id != lot_id {
        return Err(AppError::NotFound("Event not found for this lot".to_string()));
    }

    let updated_event = Event::update(&mut conn, event_id, request.into_inner().into())?;

    Ok(HttpResponse::Ok().json(updated_event))
}

pub async fn delete_event(
    pool: web::Data<DbPool>,
    path: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, AppError> {
    let (lot_id, event_id) = path.into_inner();
    let mut conn = pool.get()?;

    let event = Event::find_by_id(&mut conn, event_id)?;

    if event.lot_id != lot_id {
        return Err(AppError::NotFound("Event not found for this lot".to_string()));
    }

    Event::delete(&mut conn, event_id)?;

    Ok(HttpResponse::NoContent().finish())
} 