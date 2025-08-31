use chrono::{NaiveDate, NaiveDateTime};
use diesel::prelude::*;
use diesel::PgConnection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::schema::lots;
use crate::errors::AppError;
use rust_decimal::Decimal;
// Se importan los tipos específicos de la base de datos
use crate::models::db_types::{CropType as DbCropType, LotStatus as DbLotStatus, Point as DbPoint};
// Se importan los DTOs de la capa común para las conversiones
use kairos_common::{CreateLotRequest, UpdateLotRequest, LotQuery};


#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, AsChangeset)]
#[diesel(table_name = lots)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Lot {
    pub id: Uuid,
    pub producer_id: Uuid,
    pub lot_code: String,
    pub product_name: String,
    pub crop_type: DbCropType,
    pub estimated_quantity: Decimal,
    pub unit_of_measure: String,
    pub estimated_harvest_date: NaiveDate,
    pub actual_harvest_date: Option<NaiveDate>,
    pub current_status: DbLotStatus,
    pub additional_description: Option<String>,
    pub location_coordinates: Option<DbPoint>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, Insertable)]
#[diesel(table_name = lots)]
pub struct NewLot {
    pub producer_id: Uuid,
    pub lot_code: String,
    pub product_name: String,
    pub crop_type: DbCropType,
    pub estimated_quantity: Decimal,
    pub unit_of_measure: String,
    pub estimated_harvest_date: NaiveDate,
    pub current_status: DbLotStatus,
    pub additional_description: Option<String>,
    pub location_coordinates: Option<DbPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize, AsChangeset)]
#[diesel(table_name = lots)]
pub struct UpdateLot {
    pub lot_code: Option<String>,
    pub product_name: Option<String>,
    pub crop_type: Option<DbCropType>,
    pub estimated_quantity: Option<Decimal>,
    pub unit_of_measure: Option<String>,
    pub estimated_harvest_date: Option<NaiveDate>,
    pub actual_harvest_date: Option<NaiveDate>,
    pub current_status: Option<DbLotStatus>,
    pub additional_description: Option<String>,
    pub location_coordinates: Option<DbPoint>,
}

impl From<UpdateLotRequest> for UpdateLot {
    fn from(req: UpdateLotRequest) -> Self {
        Self {
            lot_code: req.lot_code,
            product_name: req.product_name,
            crop_type: req.crop_type.map(|ct| ct.into()),
            estimated_quantity: req.estimated_quantity,
            unit_of_measure: req.unit_of_measure,
            estimated_harvest_date: req.estimated_harvest_date,
            actual_harvest_date: req.actual_harvest_date,
            current_status: req.current_status.map(|s| s.into()),
            additional_description: req.additional_description,
            location_coordinates: req.location_coordinates.map(|p| p.into()),
}
    }
}


impl Lot {
    pub fn find_by_id(conn: &mut PgConnection, id: Uuid) -> Result<Self, AppError> {
        lots::table.find(id).first(conn)
            .map_err(AppError::from)
    }

    pub fn find_all(
        conn: &mut PgConnection,
        page: i64,
        per_page: i64,
    ) -> Result<(Vec<Self>, i64), AppError> {
        let offset = (page - 1) * per_page;
        
        let lots = lots::table
            .offset(offset)
            .limit(per_page)
            .order(lots::created_at.desc())
            .load(conn)
            .map_err(AppError::from)?;

        let total = lots::table
            .count()
            .get_result(conn)
            .map_err(AppError::from)?;

        Ok((lots, total))
    }

    pub fn find_by_producer(
        conn: &mut PgConnection,
        producer_id: Uuid,
        page: i64,
        per_page: i64,
    ) -> Result<(Vec<Self>, i64), AppError> {
        let offset = (page - 1) * per_page;
        
        let lots = lots::table
            .filter(lots::producer_id.eq(producer_id))
            .offset(offset)
            .limit(per_page)
            .order(lots::created_at.desc())
            .load(conn)
            .map_err(AppError::from)?;

        let total = lots::table
            .filter(lots::producer_id.eq(producer_id))
            .count()
            .get_result(conn)
            .map_err(AppError::from)?;

        Ok((lots, total))
    }

    pub fn find_by_producer_query(
        conn: &mut PgConnection,
        producer_id_val: Uuid,
        query: LotQuery,
    ) -> Result<(Vec<Self>, i64), AppError> {
        use crate::schema::lots::dsl::*;

        let mut query_builder = lots.into_boxed();
        // Restringir por productor
        query_builder = query_builder.filter(producer_id.eq(producer_id_val));

        if let Some(name_filter) = &query.product_name {
            query_builder = query_builder.filter(product_name.ilike(format!("%{}%", name_filter)));
        }
        if let Some(status_filter) = query.status {
            let db_status: DbLotStatus = status_filter.into();
            query_builder = query_builder.filter(current_status.eq(db_status));
        }
        if let Some(crop_type_filter) = query.crop_type {
            let db_crop_type: DbCropType = crop_type_filter.into();
            query_builder = query_builder.filter(crop_type.eq(db_crop_type));
        }

        // Ordenamiento
        if let Some(sort_key) = &query.sort_by {
            match sort_key.as_str() {
                "product_name" => {
                    query_builder = match query.sort_order.as_deref() {
                        Some("desc") => query_builder.order(product_name.desc()),
                        _ => query_builder.order(product_name.asc()),
                    };
                }
                "current_status" => {
                    query_builder = match query.sort_order.as_deref() {
                        Some("desc") => query_builder.order(current_status.desc()),
                        _ => query_builder.order(current_status.asc()),
                    };
                }
                "created_at" => {
                    query_builder = match query.sort_order.as_deref() {
                        Some("desc") => query_builder.order(created_at.desc()),
                        _ => query_builder.order(created_at.asc()),
                    };
                }
                _ => {
                    query_builder = query_builder.order(created_at.desc());
                }
            }
        } else {
            query_builder = query_builder.order(created_at.desc());
        }

        let page_val = query.page.unwrap_or(1).max(1) as i64;
        let per_val = query.per_page.unwrap_or(10).max(1) as i64;
        let offset_val = (page_val - 1) * per_val;

        // Builder para count
        let mut count_builder = lots.into_boxed().filter(producer_id.eq(producer_id_val));
        if let Some(name_filter) = &query.product_name {
            count_builder = count_builder.filter(product_name.ilike(format!("%{}%", name_filter)));
        }
        if let Some(status_filter) = query.status {
            let db_status: DbLotStatus = status_filter.into();
            count_builder = count_builder.filter(current_status.eq(db_status));
        }
        if let Some(crop_type_filter) = query.crop_type {
            let db_crop_type: DbCropType = crop_type_filter.into();
            count_builder = count_builder.filter(crop_type.eq(db_crop_type));
        }

        let results = query_builder
            .offset(offset_val)
            .limit(per_val)
            .load::<Lot>(conn)
            .map_err(AppError::from)?;

        let total_count = count_builder.count().get_result(conn).map_err(AppError::from)?;

        Ok((results, total_count))
    }

    pub fn create(conn: &mut PgConnection, producer_id: Uuid, request: CreateLotRequest) -> Result<Self, AppError> {
        // La conversión se hace manualmente aquí
        let new_lot = NewLot {
            producer_id,
            // Generar un código de lote único. Ej: 4 primeros chars del UUID de productor + 4 de un nuevo UUID
            lot_code: format!(
                "{}-{}",
                &producer_id.to_string()[..4],
                &Uuid::new_v4().to_string()[..4]
            ),
            product_name: request.product_name,
            crop_type: request.crop_type.into(),
            estimated_quantity: Decimal::from_f64_retain(request.estimated_quantity)
                .ok_or_else(|| AppError::BadRequest("Invalid decimal format for quantity".to_string()))?,
            unit_of_measure: request.unit_of_measure,
            estimated_harvest_date: request.estimated_harvest_date.date_naive(),
            current_status: DbLotStatus::Registered,
            additional_description: request.additional_description,
            location_coordinates: request.location_coordinates.map(|p| p.into()),
        };

        diesel::insert_into(lots::table)
            .values(&new_lot)
            .get_result(conn)
            .map_err(AppError::from)
    }

    pub fn update(conn: &mut PgConnection, id: Uuid, request: UpdateLotRequest) -> Result<Self, AppError> {
        let update_lot: UpdateLot = request.into();
        diesel::update(lots::table.find(id))
            .set(update_lot)
            .get_result(conn)
            .map_err(AppError::from)
    }

    pub fn delete(conn: &mut PgConnection, id: Uuid) -> Result<usize, AppError> {
        diesel::delete(lots::table.find(id))
            .execute(conn)
            .map_err(AppError::from)
    }

    pub fn find_with_filters(
        conn: &mut PgConnection,
        query: LotQuery,
    ) -> Result<(Vec<Self>, i64), crate::errors::AppError> {
        use crate::schema::lots::dsl::*;
        
        let mut query_builder = lots.into_boxed();
        
        if let Some(name_filter) = &query.product_name {
            query_builder = query_builder.filter(product_name.ilike(format!("%{}%", name_filter)));
        }
        
        if let Some(status_filter) = query.status {
            let db_status: DbLotStatus = status_filter.into();
            query_builder = query_builder.filter(current_status.eq(db_status));
        }
        
        if let Some(crop_type_filter) = query.crop_type {
            let db_crop_type: DbCropType = crop_type_filter.into();
            query_builder = query_builder.filter(crop_type.eq(db_crop_type));
        }
        
        // Aplicar ordenamiento
        if let Some(sort_by) = &query.sort_by {
            match sort_by.as_str() {
                "product_name" => {
                    query_builder = match query.sort_order.as_deref() {
                        Some("desc") => query_builder.order(product_name.desc()),
                        _ => query_builder.order(product_name.asc()),
                    };
                }
                "current_status" => {
                    query_builder = match query.sort_order.as_deref() {
                        Some("desc") => query_builder.order(current_status.desc()),
                        _ => query_builder.order(current_status.asc()),
                    };
                }
                "created_at" => {
                    query_builder = match query.sort_order.as_deref() {
                        Some("desc") => query_builder.order(created_at.desc()),
                        _ => query_builder.order(created_at.asc()),
                    };
                }
                _ => {
                    query_builder = query_builder.order(created_at.desc());
                }
            }
        } else {
            query_builder = query_builder.order(created_at.desc());
        }
        
        let page = query.page.unwrap_or(1) as i64;
        let per_page = query.per_page.unwrap_or(10) as i64;
        let offset = (page - 1) * per_page;
        
        // Construir la query de count por separado
        let mut count_builder = lots.into_boxed();
        
        if let Some(name_filter) = &query.product_name {
            count_builder = count_builder.filter(product_name.ilike(format!("%{}%", name_filter)));
        }
        
        if let Some(status_filter) = query.status {
            let db_status: DbLotStatus = status_filter.into();
            count_builder = count_builder.filter(current_status.eq(db_status));
        }
        
        if let Some(crop_type_filter) = query.crop_type {
            let db_crop_type: DbCropType = crop_type_filter.into();
            count_builder = count_builder.filter(crop_type.eq(db_crop_type));
        }
        
        let results = query_builder
            .offset(offset)
            .limit(per_page)
            .load::<Lot>(conn)
            .map_err(AppError::from)?;
        
        let total = count_builder
            .count()
            .get_result(conn)
            .map_err(AppError::from)?;
        
        Ok((results, total))
    }
} 