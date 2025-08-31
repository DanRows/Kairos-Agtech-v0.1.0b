use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    error::ErrorUnauthorized,
    http::header,
    Error, HttpMessage,
};
use futures_util::future::{ready, LocalBoxFuture, Ready};
use std::rc::Rc;
use crate::{
    auth::verify_token_strict,
    config::AppConfig,
};
use crate::errors::AppError;
use crate::auth::jwt::Claims as JwtClaims;
use crate::database::DbPool;
use crate::models::auth_event::AuthEvent;
use actix_web::web;
use serde_json::json;
use uuid::Uuid;
use actix_web::http::header::{HeaderName, HeaderValue};
use crate::handlers::debug::push_error_line;

/// Middleware para asignar y propagar X-Request-Id y trazar ciclo de vida
/// - Siempre asegura un `X-Request-Id` en request y respuesta
/// - Si `DEBUG_ROUTING=1`, loggea method, path, status y latencia
pub struct RequestTracing;

impl<S, B> Transform<S, ServiceRequest> for RequestTracing
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = RequestTracingMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(RequestTracingMiddleware { service: Rc::new(service) }))
    }
}

pub struct RequestTracingMiddleware<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for RequestTracingMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let start = std::time::Instant::now();
        // Intentar leer X-Request-Id, o generarlo
        let request_id = req
            .headers()
            .get("X-Request-Id")
            .and_then(|h| h.to_str().ok())
            .map(|s| s.to_string())
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        // Guardar en extensions para acceso por handlers/guards
        req.extensions_mut().insert(request_id.clone());

        let debug_routing = std::env::var("DEBUG_ROUTING").unwrap_or_default() == "1";
        let service = self.service.clone();
        Box::pin(async move {
            let method = req.method().clone();
            let path = req.path().to_string();
            let mut res = service.call(req).await?;
            // Propagar header en respuesta
            res.response_mut().headers_mut().insert(
                HeaderName::from_static("x-request-id"),
                HeaderValue::from_str(&request_id).unwrap(),
            );
            if debug_routing {
                let status = res.status().as_u16();
                let latency = start.elapsed().as_millis();
                log::info!(
                    target: "routing",
                    "request_id={} method={} path={} status={} latency_ms={}",
                    request_id, method, path, status, latency
                );
            }
            // Registrar errores recientes en buffer si 4xx/5xx
            let status = res.status().as_u16();
            if status >= 400 {
                push_error_line(serde_json::json!({
                    "request_id": request_id,
                    "method": method.to_string(),
                    "path": path,
                    "status": status,
                    "ts": chrono::Utc::now(),
                }));
            }
            Ok(res)
        })
    }
}

// Utilidad interna para verificar si un rol está permitido.
#[allow(dead_code)]
fn role_allowed(role: &str, allowed_roles: &[&str]) -> bool {
    allowed_roles.iter().any(|r| r.eq_ignore_ascii_case(role))
}

pub struct AuthMiddleware;

impl<S, B> Transform<S, ServiceRequest> for AuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = AuthMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(AuthMiddlewareService { service: Rc::new(service) }))
    }
}

pub struct AuthMiddlewareService<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for AuthMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        // Extraer el token del header Authorization
        let auth_header = req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "))
            .map(|s| s.to_string());

        let config = req.app_data::<actix_web::web::Data<AppConfig>>()
            .cloned()
            .map(|c| c.get_ref().clone());

        let service = self.service.clone();
        Box::pin(async move {
            if let Some(token) = auth_header {
                if let Some(config) = config {
                    match verify_token_strict(&token, &config) {
                        Ok(claims) => {
                            // Crear un nuevo request con los claims
                            let req = req;
                            req.extensions_mut().insert(claims);
                            let res = service.call(req).await?;
                            Ok(res)
                        }
                        Err(_e) => {
                            Err(AppError::Unauthorized("token_expired_or_missing".into()).into())
                        }
                    }
                } else {
                    Err(AppError::Unauthorized("token_expired_or_missing".into()).into())
                }
            } else {
                Err(AppError::Unauthorized("token_expired_or_missing".into()).into())
            }
        })
    }
}

pub struct ProducerAuthMiddleware;

impl<S, B> Transform<S, ServiceRequest> for ProducerAuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = ProducerAuthMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(ProducerAuthMiddlewareService { service: Rc::new(service) }))
    }
}

pub struct ProducerAuthMiddlewareService<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for ProducerAuthMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        // Extraer el token del header Authorization
        let auth_header = req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "))
            .map(|s| s.to_string());

        let config = req.app_data::<actix_web::web::Data<AppConfig>>()
            .cloned()
            .map(|c| c.get_ref().clone());

        let service = self.service.clone();
        Box::pin(async move {
            if let Some(token) = auth_header {
                if let Some(config) = config {
                    match verify_token_strict(&token, &config) {
                        Ok(claims) => {
                            // Extraer el producer_id del token
                            let producer_id = match uuid::Uuid::parse_str(&claims.sub.to_string()) {
                                Ok(id) => id,
                                Err(_) => {
                                    return Err(ErrorUnauthorized("Invalid producer ID in token"));
                                }
                            };

                            // Buscar el productor en la base de datos
                            let pool = req.app_data::<actix_web::web::Data<crate::database::DbPool>>()
                                .ok_or_else(|| ErrorUnauthorized("Database pool not available"))?;

                            let mut conn = pool.get()
                                .map_err(|_| ErrorUnauthorized("Database connection failed"))?;

                            let producer = crate::models::producer::Producer::find_by_id(&mut conn, producer_id)
                                .map_err(|_| ErrorUnauthorized("Producer not found"))?;

                            // Verificar que el productor está activo
                            if !producer.is_active {
                                return Err(ErrorUnauthorized("Producer account is inactive"));
                            }

                            // Crear un nuevo request con el productor y los claims
                            let req = req;
                            req.extensions_mut().insert(producer);
                            req.extensions_mut().insert(claims);

                            // Continuar con el request
                            let res = service.call(req).await?;
                            Ok(res)
                        }
                        Err(e) => {
                            Err(ErrorUnauthorized(format!("Invalid token: {}", e)))
                        }
                    }
                } else {
                    Err(ErrorUnauthorized("Configuration not available"))
                }
            } else {
                Err(ErrorUnauthorized("Missing authorization header"))
            }
        })
    }
}

/// RoleGuard: valida que el `claims.role` del JWT esté permitido para el scope.
/// - 401 si no hay token o claims
/// - 403 si el rol no está permitido
pub struct RoleGuard {
    allowed_roles: Vec<String>,
}

impl RoleGuard {
    pub fn allow(roles: &[&str]) -> Self {
        Self { allowed_roles: roles.iter().map(|s| s.to_string()).collect() }
    }
}

impl<S, B> Transform<S, ServiceRequest> for RoleGuard
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = RoleGuardMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        let allowed_roles = self.allowed_roles.clone();
        ready(Ok(RoleGuardMiddleware { service: Rc::new(service), allowed_roles }))
    }
}

pub struct RoleGuardMiddleware<S> {
    service: Rc<S>,
    allowed_roles: Vec<String>,
}

impl<S, B> Service<ServiceRequest> for RoleGuardMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let allowed_roles = self.allowed_roles.clone();

        // Posible configuración y pool para auditoría
        let config = req
            .app_data::<web::Data<AppConfig>>()
            .cloned()
            .map(|c| c.get_ref().clone());
        let pool = req.app_data::<web::Data<DbPool>>().cloned();

        let service = self.service.clone();
        Box::pin(async move {
            // Intentar obtener claims desde extensions; si no, verificar Authorization
            let mut maybe_claims: Option<JwtClaims> = req.extensions().get::<JwtClaims>().cloned();
            if maybe_claims.is_none() {
                // Leer token del header si existe
                let auth_header = req
                    .headers()
                    .get(header::AUTHORIZATION)
                    .and_then(|h| h.to_str().ok())
                    .and_then(|h| h.strip_prefix("Bearer "))
                    .map(|s| s.to_string());

                if let (Some(token), Some(cfg)) = (auth_header, config.clone()) {
                    if let Ok(claims) = crate::auth::verify_token_strict(&token, &cfg) {
                        // Inyectar para el resto de la cadena
                        req.extensions_mut().insert(claims.clone());
                        maybe_claims = Some(claims);
                    }
                }
            }

            let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
            let ua = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
            let path = req.path().to_string();
            let request_id = req.extensions().get::<String>().cloned().unwrap_or_default();

            let claims = match maybe_claims {
                Some(c) => c,
                None => {
                    // 401: sin autenticación
                    if let Some(pool) = pool {
                        if let Ok(mut conn) = pool.get() {
                            let _ = AuthEvent::log(
                                &mut conn,
                                None,
                                "rbac_denied",
                                None,
                                ip.clone(),
                                ua.clone(),
                                Some(json!({"path": path, "reason": "missing_claims", "method": req.method().to_string(), "request_id": request_id})),
                            );
                            // Salida directa para visibilidad
                            if std::env::var("LOG_AUTH_EVENTS").unwrap_or_default() == "1" {
                                println!("{}", serde_json::json!({"kind":"rbac","event":"missing_claims","path":path}).to_string());
                            }
                        }
                    }
                    return Err(crate::errors::AppError::Unauthorized("token_expired_or_missing".into()).into());
                }
            };

            if !allowed_roles.iter().any(|r| r.eq_ignore_ascii_case(&claims.role)) {
                // 403: rol no permitido
                if let Some(pool) = pool {
                    if let Ok(mut conn) = pool.get() {
                        let _ = AuthEvent::log(
                            &mut conn,
                            Some(claims.sub),
                            "rbac_denied",
                            Some(claims.jti.clone()),
                            ip.clone(),
                            ua.clone(),
                            Some(json!({
                                "path": path,
                                "role": claims.role,
                                "allowed_roles": allowed_roles,
                                "method": req.method().to_string(),
                                "request_id": request_id,
                            })),
                        );
                        if std::env::var("LOG_AUTH_EVENTS").unwrap_or_default() == "1" {
                            println!("{}", serde_json::json!({"kind":"rbac","event":"denied","path":path,"role":claims.role,"allowed":allowed_roles}).to_string());
                        }
                    }
                }
                // Log amigable para depuración en terminal
                log::warn!(
                    target: "rbac",
                    "rbac_denied path={} role={} allowed={} user_id={} jti={}",
                    path,
                    claims.role,
                    allowed_roles.join(","),
                    claims.sub,
                    claims.jti
                );
                return Err(crate::errors::AppError::Forbidden("insufficient_permissions".into()).into());
            }

            let res = service.call(req).await?;
            Ok(res)
        })
    }
}