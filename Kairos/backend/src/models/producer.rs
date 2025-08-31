use diesel::prelude::*;
use diesel::pg::PgConnection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::NaiveDateTime;
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{SaltString, PasswordHash, rand_core::OsRng};
use crate::schema::producers;
use crate::errors::AppError;
// Se importan los tipos específicos de la base de datos
use crate::models::db_types::{Language, ProducerStatus};
// Se importan los DTOs de la capa común para las conversiones
use kairos_common::{UpdateProducerRequest, ProducerQuery, RegisterProducerRequest};

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, AsChangeset)]
#[diesel(table_name = producers)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Producer {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub password_hash: String,
    pub farm_name: Option<String>,
    pub phone: Option<String>,
    pub language_preference: Language,
    pub is_active: bool,
    pub email_verified: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub status: ProducerStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, Insertable)]
#[diesel(table_name = producers)]
pub struct NewProducer {
    pub full_name: String,
    pub email: String,
    pub password_hash: String,
    pub farm_name: Option<String>,
    pub phone: Option<String>,
    pub language_preference: Language,
    pub is_active: bool,
    pub email_verified: bool,
    pub status: ProducerStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, AsChangeset)]
#[diesel(table_name = producers)]
pub struct UpdateProducer {
    pub full_name: Option<String>,
    pub farm_name: Option<String>,
    pub phone: Option<String>,
    pub language_preference: Option<Language>,
    pub status: Option<ProducerStatus>,
    pub is_active: Option<bool>,
}

impl From<RegisterProducerRequest> for NewProducer {
    fn from(request: RegisterProducerRequest) -> Self {
        // Hash por Argon2id
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let hashed_password = argon2
            .hash_password(request.password.as_bytes(), &salt)
            .expect("Failed to hash password")
            .to_string();
            
        Self {
            full_name: request.full_name,
            email: request.email,
            password_hash: hashed_password,
            farm_name: request.farm_name,
            phone: request.phone,
            language_preference: request.language_preference.unwrap_or_default().into(),
            status: ProducerStatus::Pending, // Estado inicial por defecto
            is_active: true,
            email_verified: false,
        }
    }
}

impl From<UpdateProducerRequest> for UpdateProducer {
    fn from(req: UpdateProducerRequest) -> Self {
        Self {
            full_name: req.full_name,
            farm_name: req.farm_name,
            phone: req.phone,
            language_preference: req.language_preference.map(|l| l.into()),
            status: req.status.map(|s| s.into()),
            is_active: req.is_active,
        }
    }
}

impl Producer {
    pub fn find_by_id(conn: &mut PgConnection, id: Uuid) -> Result<Self, AppError> {
        producers::table.find(id).first(conn)
            .map_err(AppError::from)
    }

    pub fn find_by_email(conn: &mut PgConnection, email: &str) -> Result<Self, AppError> {
        producers::table
            .filter(producers::email.eq(email))
            .first(conn)
            .map_err(AppError::from)
    }

    pub fn find_all(
        conn: &mut PgConnection,
        page: i64,
        per_page: i64,
    ) -> Result<(Vec<Self>, i64), AppError> {
        let offset = (page - 1) * per_page;
        
        let producers = producers::table
            .offset(offset)
            .limit(per_page)
            .order(producers::created_at.desc())
            .load(conn)
            .map_err(AppError::from)?;

        let total = producers::table
            .count()
            .get_result(conn)
            .map_err(AppError::from)?;

        Ok((producers, total))
    }

    pub fn create(conn: &mut PgConnection, request: RegisterProducerRequest) -> Result<Self, AppError> {
        let new_producer: NewProducer = request.into();
        diesel::insert_into(producers::table)
            .values(&new_producer)
            .get_result(conn)
            .map_err(AppError::from)
    }

    pub fn update(conn: &mut PgConnection, id: Uuid, update_req: UpdateProducerRequest) -> Result<Self, AppError> {
        let update_producer: UpdateProducer = update_req.into();
        diesel::update(producers::table.find(id))
            .set(update_producer)
            .get_result(conn)
            .map_err(AppError::from)
    }

    pub fn delete(conn: &mut PgConnection, id: Uuid) -> Result<usize, AppError> {
        diesel::delete(producers::table.find(id))
            .execute(conn)
            .map_err(AppError::from)
    }

    pub fn authenticate(conn: &mut PgConnection, email: &str, password: &str) -> Result<Self, AppError> {
        let producer = Self::find_by_email(conn, email)?;

        // Verificar contraseña con Argon2
        let phc = &producer.password_hash;
        let is_valid = PasswordHash::new(phc)
            .ok()
            .and_then(|parsed| Argon2::default().verify_password(password.as_bytes(), &parsed).ok())
            .is_some();

        if is_valid {
            Ok(producer)
        } else {
            Err(AppError::Unauthorized("Invalid credentials".to_string()))
        }
    }

    pub fn find_with_filters(
        conn: &mut PgConnection,
        query: ProducerQuery,
    ) -> Result<(Vec<Self>, i64), AppError> {
        use crate::schema::producers::dsl::*;
        
        let mut query_builder = producers.into_boxed();
        
        if let Some(ref name_filter) = query.name {
            query_builder = query_builder.filter(full_name.ilike(format!("%{}%", name_filter)));
        }
        
        if let Some(ref email_filter) = query.email {
            query_builder = query_builder.filter(email.ilike(format!("%{}%", email_filter)));
        }
        
        if let Some(active_filter) = query.is_active {
            query_builder = query_builder.filter(is_active.eq(active_filter));
        }

        if let Some(language_filter) = query.language {
            let db_lang: Language = language_filter.into();
            query_builder = query_builder.filter(language_preference.eq(db_lang));
        }

        if let Some(status_filter) = query.status {
            let db_status: ProducerStatus = status_filter.into();
            query_builder = query_builder.filter(status.eq(db_status));
        }
        
        // Aplicar ordenamiento
        if let Some(ref sort_by) = query.sort_by {
            match sort_by.as_str() {
                "full_name" => {
                    query_builder = match query.sort_order.as_deref() {
                        Some("desc") => query_builder.order(full_name.desc()),
                        _ => query_builder.order(full_name.asc()),
                    };
                }
                "email" => {
                    query_builder = match query.sort_order.as_deref() {
                        Some("desc") => query_builder.order(email.desc()),
                        _ => query_builder.order(email.asc()),
                    };
                }
                "created_at" => {
                    query_builder = match query.sort_order.as_deref() {
                        Some("desc") => query_builder.order(created_at.desc()),
                        _ => query_builder.order(created_at.asc()),
                    };
                }
                "language_preference" => {
                    query_builder = match query.sort_order.as_deref() {
                        Some("desc") => query_builder.order(language_preference.desc()),
                        _ => query_builder.order(language_preference.asc()),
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
        let mut count_builder = producers.into_boxed();
        
        if let Some(ref name_filter) = query.name {
            count_builder = count_builder.filter(full_name.ilike(format!("%{}%", name_filter)));
        }
        
        if let Some(ref email_filter) = query.email {
            count_builder = count_builder.filter(email.ilike(format!("%{}%", email_filter)));
        }
        
        if let Some(active_filter) = query.is_active {
            count_builder = count_builder.filter(is_active.eq(active_filter));
        }

        if let Some(language_filter) = query.language {
            let db_lang: Language = language_filter.into();
            count_builder = count_builder.filter(language_preference.eq(db_lang));
        }

        if let Some(status_filter) = query.status {
            let db_status: ProducerStatus = status_filter.into();
            count_builder = count_builder.filter(status.eq(db_status));
        }
        
        let results = query_builder
            .offset(offset)
            .limit(per_page)
            .load::<Producer>(conn)
            .map_err(AppError::from)?;
        
        let total = count_builder
            .count()
            .get_result(conn)
            .map_err(AppError::from)?;
        
        Ok((results, total))
    }
} 