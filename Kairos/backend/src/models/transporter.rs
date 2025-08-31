use diesel::prelude::*;
use diesel::pg::PgConnection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::NaiveDateTime;
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{SaltString, PasswordHash, rand_core::OsRng};
use crate::schema::transporters;
use crate::errors::AppError;
use crate::models::db_types::Language;

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, AsChangeset)]
#[diesel(table_name = transporters)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Transporter {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub password_hash: String,
    pub phone: Option<String>,
    pub language_preference: Language,
    pub is_active: bool,
    pub email_verified: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, Insertable)]
#[diesel(table_name = transporters)]
pub struct NewTransporter {
    pub full_name: String,
    pub email: String,
    pub password_hash: String,
    pub phone: Option<String>,
    pub language_preference: Language,
    pub is_active: bool,
    pub email_verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, AsChangeset)]
#[diesel(table_name = transporters)]
pub struct UpdateTransporter {
    pub full_name: Option<String>,
    pub phone: Option<String>,
    pub language_preference: Option<Language>,
    pub is_active: Option<bool>,
}

impl Transporter {
    pub fn find_by_id(conn: &mut PgConnection, id: Uuid) -> Result<Self, AppError> {
        transporters::table.find(id).first(conn).map_err(AppError::from)
    }
    pub fn find_by_email(conn: &mut PgConnection, email: &str) -> Result<Self, AppError> {
        transporters::table.filter(transporters::email.eq(email)).first(conn).map_err(AppError::from)
    }
    pub fn create(conn: &mut PgConnection, full_name: String, email: String, password: String, phone: Option<String>, language: Option<crate::models::db_types::Language>) -> Result<Self, AppError> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let hashed_password = argon2.hash_password(password.as_bytes(), &salt).expect("Failed to hash password").to_string();
        let new_row = NewTransporter {
            full_name,
            email,
            password_hash: hashed_password,
            phone,
            language_preference: language.unwrap_or(Language::Spanish),
            is_active: true,
            email_verified: false,
        };
        diesel::insert_into(transporters::table).values(&new_row).get_result(conn).map_err(AppError::from)
    }
    pub fn authenticate(conn: &mut PgConnection, email: &str, password: &str) -> Result<Self, AppError> {
        let user = Self::find_by_email(conn, email)?;
        let phc = &user.password_hash;
        let ok = PasswordHash::new(phc)
            .ok()
            .and_then(|parsed| Argon2::default().verify_password(password.as_bytes(), &parsed).ok())
            .is_some();
        if ok { Ok(user) } else { Err(AppError::Unauthorized("Invalid credentials".to_string())) }
    }
}


