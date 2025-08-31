use chrono::{DateTime, Utc};
use diesel::prelude::*;
use diesel::PgConnection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::schema::refresh_tokens;
use crate::errors::AppError;

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, AsChangeset)]
#[diesel(table_name = refresh_tokens)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct RefreshToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: String,
    pub jti: String,
    pub parent_jti: Option<String>,
    pub user_agent: Option<String>,
    pub ip: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub expires_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub revoked_reason: Option<String>,
    pub role: String,
}

impl RefreshToken {
    pub fn create(
        conn: &mut PgConnection,
        user_id: Uuid,
        token_hash: String,
        jti: String,
        parent_jti: Option<String>,
        expires_at: DateTime<Utc>,
        user_agent: Option<String>,
        ip: Option<String>,
        role: String,
    ) -> Result<Self, AppError> {
        let new_row = RefreshToken {
            id: Uuid::new_v4(),
            user_id,
            token_hash,
            jti,
            parent_jti,
            user_agent,
            ip,
            created_at: Utc::now(),
            last_used_at: None,
            expires_at,
            revoked_at: None,
            revoked_reason: None,
            role,
        };
        diesel::insert_into(refresh_tokens::table)
            .values(&new_row)
            .get_result(conn)
            .map_err(AppError::from)
    }

    pub fn find_by_jti(conn: &mut PgConnection, jti_val: &str) -> Result<Self, AppError> {
        use crate::schema::refresh_tokens::dsl::*;
        refresh_tokens
            .filter(jti.eq(jti_val))
            .first(conn)
            .map_err(AppError::from)
    }

    pub fn revoke(conn: &mut PgConnection, token_id: Uuid, reason: Option<String>) -> Result<usize, AppError> {
        use crate::schema::refresh_tokens::dsl::*;
        diesel::update(refresh_tokens.find(token_id))
            .set((revoked_at.eq(Utc::now()), revoked_reason.eq(reason)))
            .execute(conn)
            .map_err(AppError::from)
    }

    pub fn revoke_all_for_user(conn: &mut PgConnection, uid: Uuid, reason: Option<String>) -> Result<usize, AppError> {
        use crate::schema::refresh_tokens::dsl::*;
        diesel::update(refresh_tokens.filter(user_id.eq(uid)).filter(revoked_at.is_null()))
            .set((revoked_at.eq(Utc::now()), revoked_reason.eq(reason)))
            .execute(conn)
            .map_err(AppError::from)
    }
}


