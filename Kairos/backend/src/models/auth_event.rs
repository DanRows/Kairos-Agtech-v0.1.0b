use chrono::{DateTime, Utc};
use diesel::prelude::*;
use diesel::PgConnection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::schema::auth_events;
use crate::errors::AppError;

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable)]
#[diesel(table_name = auth_events)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct AuthEvent {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub event_type: String,
    pub jti: Option<String>,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub details: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

impl AuthEvent {
    pub fn log(
        conn: &mut PgConnection,
        user_id: Option<Uuid>,
        event_type: &str,
        jti: Option<String>,
        ip: Option<String>,
        user_agent: Option<String>,
        details: Option<serde_json::Value>,
    ) -> Result<Self, AppError> {
        let event = AuthEvent {
            id: Uuid::new_v4(),
            user_id,
            event_type: event_type.to_string(),
            jti,
            ip,
            user_agent,
            details,
            created_at: Utc::now(),
        };
        // Depurador en terminal: si LOG_AUTH_EVENTS=1, imprimimos el evento en stdout
        if std::env::var("LOG_AUTH_EVENTS").unwrap_or_default() == "1" {
            let json_details = event.details.clone().unwrap_or_else(|| serde_json::json!({}));
            // Trazas con tracing (si está habilitado)
            log::info!(
                target: "auth_event",
                "auth_event event_type={} user_id={} jti={} ip={} ua={} details={}",
                event.event_type,
                event.user_id.unwrap_or_else(|| Uuid::nil()),
                event.jti.clone().unwrap_or_default(),
                event.ip.clone().unwrap_or_default(),
                event.user_agent.clone().unwrap_or_default(),
                json_details
            );
            // Salida directa al terminal (STDOUT) para depuración en vivo
            let line = serde_json::json!({
                "kind": "auth_event",
                "event_type": event.event_type,
                "user_id": event.user_id,
                "jti": event.jti,
                "ip": event.ip,
                "ua": event.user_agent,
                "details": json_details,
                // Campos redundantes útiles para grep rápido
                "path": json_details.get("path"),
                "role": json_details.get("role"),
                "method": json_details.get("method"),
                "ts": event.created_at,
            });
            println!("{}", line);
        }
        diesel::insert_into(auth_events::table)
            .values(&event)
            .get_result(conn)
            .map_err(AppError::from)
    }

    pub fn list_filtered(
        conn: &mut PgConnection,
        event_type_filter: Option<&str>,
        user_id_filter: Option<Uuid>,
        start: Option<DateTime<Utc>>,
        end: Option<DateTime<Utc>>,
        page: i64,
        per_page: i64,
    ) -> Result<(Vec<Self>, i64), AppError> {
        use crate::schema::auth_events::dsl as ae;
        use diesel::prelude::*;

        let page = if page < 1 { 1 } else { page };
        let per_page = per_page.clamp(1, 100);
        let offset = (page - 1) * per_page;

        // Query de items
        let mut items_q = ae::auth_events.into_boxed();
        if let Some(et) = event_type_filter { items_q = items_q.filter(ae::event_type.eq(et)); }
        if let Some(uid) = user_id_filter { items_q = items_q.filter(ae::user_id.eq(uid)); }
        if let Some(start_dt) = start { items_q = items_q.filter(ae::created_at.ge(start_dt)); }
        if let Some(end_dt) = end { items_q = items_q.filter(ae::created_at.le(end_dt)); }

        let items: Vec<Self> = items_q
            .order(ae::created_at.desc())
            .offset(offset)
            .limit(per_page)
            .load(conn)
            .map_err(AppError::from)?;

        // Query de conteo total
        let mut count_q = ae::auth_events.into_boxed();
        if let Some(et) = event_type_filter { count_q = count_q.filter(ae::event_type.eq(et)); }
        if let Some(uid) = user_id_filter { count_q = count_q.filter(ae::user_id.eq(uid)); }
        if let Some(start_dt) = start { count_q = count_q.filter(ae::created_at.ge(start_dt)); }
        if let Some(end_dt) = end { count_q = count_q.filter(ae::created_at.le(end_dt)); }
        let total: i64 = count_q.count().get_result(conn).map_err(AppError::from)?;

        Ok((items, total))
    }
}


