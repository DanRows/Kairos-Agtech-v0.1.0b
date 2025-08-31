use chrono::{DateTime, Duration, Utc};
use diesel::prelude::*;
use diesel::PgConnection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sha2::{Digest, Sha256};
use crate::errors::AppError;

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable)]
#[diesel(table_name = crate::schema::email_verification_tokens)]
pub struct EmailVerificationToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable)]
#[diesel(table_name = crate::schema::password_reset_tokens)]
pub struct PasswordResetToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
}

impl EmailVerificationToken {
    pub fn create(conn: &mut PgConnection, user_id: Uuid, plain: &str) -> Result<Self, AppError> {
        let mut hasher = Sha256::new();
        hasher.update(plain.as_bytes());
        let token_hash = format!("{:x}", hasher.finalize());
        let row = EmailVerificationToken {
            id: Uuid::new_v4(),
            user_id,
            token_hash,
            created_at: Utc::now(),
            expires_at: Utc::now() + Duration::hours(24),
            used_at: None,
        };
        diesel::insert_into(crate::schema::email_verification_tokens::table)
            .values(&row)
            .get_result(conn)
            .map_err(AppError::from)
    }

    pub fn find_valid_by_user_and_hash(
        conn: &mut PgConnection,
        user: Uuid,
        hash: &str,
    ) -> Result<Self, AppError> {
        use crate::schema::email_verification_tokens::dsl as t;
        t::email_verification_tokens
            .filter(t::user_id.eq(user))
            .filter(t::token_hash.eq(hash))
            .filter(t::used_at.is_null())
            .filter(t::expires_at.gt(Utc::now()))
            .first::<Self>(conn)
            .map_err(AppError::from)
    }

    pub fn mark_used(conn: &mut PgConnection, id: Uuid) -> Result<usize, AppError> {
        use crate::schema::email_verification_tokens::dsl as t;
        diesel::update(t::email_verification_tokens.find(id))
            .set(t::used_at.eq(Utc::now()))
            .execute(conn)
            .map_err(AppError::from)
    }
}

impl PasswordResetToken {
    pub fn create(conn: &mut PgConnection, user_id: Uuid, plain: &str) -> Result<Self, AppError> {
        let mut hasher = Sha256::new();
        hasher.update(plain.as_bytes());
        let token_hash = format!("{:x}", hasher.finalize());
        let row = PasswordResetToken {
            id: Uuid::new_v4(),
            user_id,
            token_hash,
            created_at: Utc::now(),
            expires_at: Utc::now() + Duration::hours(1),
            used_at: None,
        };
        diesel::insert_into(crate::schema::password_reset_tokens::table)
            .values(&row)
            .get_result(conn)
            .map_err(AppError::from)
    }

    pub fn find_valid_by_user_and_hash(
        conn: &mut PgConnection,
        user: Uuid,
        hash: &str,
    ) -> Result<Self, AppError> {
        use crate::schema::password_reset_tokens::dsl as t;
        t::password_reset_tokens
            .filter(t::user_id.eq(user))
            .filter(t::token_hash.eq(hash))
            .filter(t::used_at.is_null())
            .filter(t::expires_at.gt(Utc::now()))
            .first::<Self>(conn)
            .map_err(AppError::from)
    }

    pub fn mark_used(conn: &mut PgConnection, id: Uuid) -> Result<usize, AppError> {
        use crate::schema::password_reset_tokens::dsl as t;
        diesel::update(t::password_reset_tokens.find(id))
            .set(t::used_at.eq(Utc::now()))
            .execute(conn)
            .map_err(AppError::from)
    }
}


