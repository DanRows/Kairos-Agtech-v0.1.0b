use chrono::NaiveDateTime;
use diesel::prelude::*;
use diesel::PgConnection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::schema::events;
use crate::errors::AppError;
// Se importan los tipos específicos de la base de datos
use crate::models::db_types::{EventType, Point};
// Se importan los DTOs de la capa común para las conversiones
use kairos_common::{CreateEventRequest, EventQuery, UpdateEventRequest};

// El struct principal de la base de datos. Usa los tipos de DB.
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, AsChangeset)]
#[diesel(table_name = events)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Event {
    pub id: Uuid,
    pub lot_id: Uuid,
    pub event_type: EventType,
    pub description: Option<String>,
    pub event_location: Option<String>,
    pub coordinates: Option<Point>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: NaiveDateTime,
}

// Struct para crear un nuevo evento. Usa los tipos de DB.
#[derive(Debug, Clone, Serialize, Deserialize, Insertable)]
#[diesel(table_name = events)]
pub struct NewEvent {
    pub lot_id: Uuid,
    pub event_type: EventType,
    pub description: Option<String>,
    pub event_location: Option<String>,
    pub coordinates: Option<Point>,
    pub metadata: Option<serde_json::Value>,
}

// Struct para actualizar un evento. Usa los tipos de DB.
#[derive(Debug, Clone, Serialize, Deserialize, AsChangeset)]
#[diesel(table_name = events)]
pub struct UpdateEvent {
    pub event_type: Option<EventType>,
    pub description: Option<String>,
    pub event_location: Option<String>,
    pub coordinates: Option<Point>,
    pub metadata: Option<serde_json::Value>,
}

// Conversión desde el DTO común al modelo de la DB `NewEvent`.
// Se elimina el campo `lot_id` que no viene en el DTO.
impl From<CreateEventRequest> for NewEvent {
    fn from(request: CreateEventRequest) -> Self {
        Self {
            lot_id: Uuid::nil(), // Se pone un valor dummy, el real se asignará en `create`
            event_type: request.event_type.into(),
            description: request.description,
            event_location: request.event_location,
            coordinates: request.coordinates.map(|p| p.into()),
            metadata: request.metadata,
        }
    }
}

// Conversión desde el DTO común al modelo de la DB `UpdateEvent`.
impl From<UpdateEventRequest> for UpdateEvent {
    fn from(req: UpdateEventRequest) -> Self {
        UpdateEvent {
            event_type: req.event_type.map(|et| et.into()),
            description: req.description,
            event_location: req.event_location,
            coordinates: req.coordinates.map(|p| p.into()),
            metadata: req.metadata,
        }
    }
}

impl Event {
    pub fn find_by_id(conn: &mut PgConnection, id: Uuid) -> Result<Self, AppError> {
        events::table.find(id).first(conn)
            .map_err(AppError::from)
    }

    pub fn find_all(
        conn: &mut PgConnection,
        page: i64,
        per_page: i64,
    ) -> Result<(Vec<Self>, i64), AppError> {
        let offset = (page - 1) * per_page;
        
        let events = events::table
            .offset(offset)
            .limit(per_page)
            .order(events::created_at.desc())
            .load(conn)
            .map_err(AppError::from)?;

        let total = events::table
            .count()
            .get_result(conn)
            .map_err(AppError::from)?;

        Ok((events, total))
    }

    pub fn find_by_lot(
        conn: &mut PgConnection,
        lot_id: Uuid,
        page: i64,
        per_page: i64,
    ) -> Result<(Vec<Self>, i64), AppError> {
        let offset = (page - 1) * per_page;
        
        let events = events::table
            .filter(events::lot_id.eq(lot_id))
            .offset(offset)
            .limit(per_page)
            .order(events::created_at.desc())
            .load(conn)
            .map_err(AppError::from)?;

        let total = events::table
            .filter(events::lot_id.eq(lot_id))
            .count()
            .get_result(conn)
            .map_err(AppError::from)?;

        Ok((events, total))
    }

    pub fn create(conn: &mut PgConnection, lot_id: Uuid, request: CreateEventRequest) -> Result<Self, AppError> {
        let mut new_event: NewEvent = request.into();
        new_event.lot_id = lot_id; // Asignar el lot_id real aquí

        diesel::insert_into(events::table)
            .values(&new_event)
            .get_result(conn)
            .map_err(AppError::from)
    }

    pub fn update(conn: &mut PgConnection, id: Uuid, update_event: UpdateEvent) -> Result<Self, AppError> {
        diesel::update(events::table.find(id))
            .set(update_event)
            .get_result(conn)
            .map_err(AppError::from)
    }

    pub fn delete(conn: &mut PgConnection, id: Uuid) -> Result<usize, AppError> {
        diesel::delete(events::table.find(id))
            .execute(conn)
            .map_err(AppError::from)
    }

    pub fn find_with_filters(
        conn: &mut PgConnection,
        query: EventQuery,
    ) -> Result<Vec<Self>, AppError> {
        use crate::schema::events::dsl::*;
        
        let mut query_builder = events.into_boxed();

        // Aplicar filtros
        if let Some(event_type_filter) = query.event_type {
            // Convertimos el tipo común al tipo de DB para la consulta
            let db_event_type: EventType = event_type_filter.into();
            query_builder = query_builder.filter(event_type.eq(db_event_type));
        }
        if let Some(lot_id_filter) = query.lot_id {
            query_builder = query_builder.filter(lot_id.eq(lot_id_filter));
        }

        // Aplicar ordenamiento
        match query.sort_by.as_deref() {
            Some("created_at") => {
                query_builder = match query.sort_order.as_deref() {
                    Some("desc") => query_builder.order(created_at.desc()),
                    _ => query_builder.order(created_at.asc()),
                };
            }
            Some("event_type") => {
                query_builder = match query.sort_order.as_deref() {
                    Some("desc") => query_builder.order(event_type.desc()),
                    _ => query_builder.order(event_type.asc()),
                };
            }
            _ => {
                query_builder = query_builder.order(created_at.desc());
            }
        }

        // Aplicar paginación
        let offset = (query.page.unwrap_or(1) - 1) * query.per_page.unwrap_or(10);
        query_builder = query_builder
            .limit(query.per_page.unwrap_or(10) as i64)
            .offset(offset as i64);

        let results = query_builder.load::<Event>(conn)?;
        Ok(results)
    }
} 