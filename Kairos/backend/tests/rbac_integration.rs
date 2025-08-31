use actix_web::{test, web, App};
use kairos_backend as backend;
use serde_json::json;
use diesel::prelude::*;

// Tests mínimos RBAC: 200 en rutas permitidas, 403 en denegadas

#[actix_web::test]
async fn rbac_producer_can_access_lots_but_forbidden_on_shipments_and_configs() {
    dotenv::dotenv().ok();
    if let Ok(test_db) = std::env::var("TEST_DATABASE_URL") { std::env::set_var("DATABASE_URL", test_db); }
    std::env::set_var("ENABLE_REFRESH_COOKIE", "0");
    std::env::set_var("ALLOW_REFRESH_BODY", "1");
    std::env::set_var("JWT_SECRET", "dev_super_secret_change_me_32chars_min");
    std::env::set_var("JWT_ISS", "kairos.local");
    std::env::set_var("JWT_AUD", "kairos.frontend");

    let pool = backend::database::establish_connection();
    backend::database::ensure_migrations(&pool);

    // limpiar
    {
        let mut conn = pool.get().unwrap();
        diesel::sql_query("TRUNCATE TABLE refresh_tokens, email_verification_tokens, password_reset_tokens, events, lots, producers CASCADE").execute(&mut conn).unwrap();
    }

    let config = backend::config::AppConfig::from_env();
    let app = test::init_service(App::new()
        .app_data(web::Data::new(config.clone()))
        .app_data(web::Data::new(pool.clone()))
        .configure(|c| backend::routes::configure(c, &config))
    ).await;

    // registrar y aprobar producer
    let req = test::TestRequest::post().uri("/auth/register_as").set_json(&json!({
        "role": "producer",
        "full_name": "P1",
        "email": "p1@example.com",
        "password": "Secret123!"
    })).to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    {
        use backend::schema::producers::dsl as p;
        let mut conn = pool.get().unwrap();
        diesel::update(p::producers.filter(p::email.eq("p1@example.com")))
            .set((p::email_verified.eq(true), p::is_active.eq(true), p::status.eq(backend::models::db_types::ProducerStatus::Approved)))
            .execute(&mut conn)
            .unwrap();
    }
    // login
    let req = test::TestRequest::post().uri("/auth/login").set_json(&json!({"email":"p1@example.com","password":"Secret123!"})).to_request();
    let resp = test::call_service(&app, req).await;
    let body = test::read_body(resp).await;
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let access = v.get("access_token").and_then(|x| x.as_str()).unwrap().to_string();
    // Validar claim.role
    let claims = backend::auth::verify_token_strict(&access, &config).unwrap();
    assert_eq!(claims.role.to_ascii_lowercase(), "producer");

    // allowed: /lots
    let req = test::TestRequest::get().uri("/lots").insert_header(("Authorization", format!("Bearer {}", access))).to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    // forbidden: /shipments
    let req = test::TestRequest::get().uri("/shipments").insert_header(("Authorization", format!("Bearer {}", access))).to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 403);

    // forbidden: /configs
    let req = test::TestRequest::get().uri("/configs").insert_header(("Authorization", format!("Bearer {}", access))).to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 403);
}

#[actix_web::test]
async fn rbac_transporter_can_access_shipments_but_forbidden_on_lots_and_configs() {
    dotenv::dotenv().ok();
    if let Ok(test_db) = std::env::var("TEST_DATABASE_URL") { std::env::set_var("DATABASE_URL", test_db); }
    std::env::set_var("ENABLE_REFRESH_COOKIE", "0");
    std::env::set_var("ALLOW_REFRESH_BODY", "1");
    std::env::set_var("JWT_SECRET", "dev_super_secret_change_me_32chars_min");
    std::env::set_var("JWT_ISS", "kairos.local");
    std::env::set_var("JWT_AUD", "kairos.frontend");

    let pool = backend::database::establish_connection();
    backend::database::ensure_migrations(&pool);

    // limpiar
    {
        let mut conn = pool.get().unwrap();
        diesel::sql_query("TRUNCATE TABLE refresh_tokens, email_verification_tokens, password_reset_tokens, events, lots, producers, transporters CASCADE").execute(&mut conn).unwrap();
    }

    let config = backend::config::AppConfig::from_env();
    let app = test::init_service(App::new()
        .app_data(web::Data::new(config.clone()))
        .app_data(web::Data::new(pool.clone()))
        .configure(|c| backend::routes::configure(c, &config))
    ).await;

    // registrar transporter
    let req = test::TestRequest::post().uri("/auth/register_as").set_json(&json!({
        "role": "transporter",
        "full_name": "T1",
        "email": "t1@example.com",
        "password": "Secret123!"
    })).to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    // login
    let req = test::TestRequest::post().uri("/auth/login").set_json(&json!({"email":"t1@example.com","password":"Secret123!"})).to_request();
    let resp = test::call_service(&app, req).await;
    let body = test::read_body(resp).await;
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let access = v.get("access_token").and_then(|x| x.as_str()).unwrap().to_string();
    let claims = backend::auth::verify_token_strict(&access, &config).unwrap();
    assert_eq!(claims.role.to_ascii_lowercase(), "transporter");

    // allowed: /shipments
    let req = test::TestRequest::get().uri("/shipments").insert_header(("Authorization", format!("Bearer {}", access))).to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    // forbidden: /lots
    let req = test::TestRequest::get().uri("/lots").insert_header(("Authorization", format!("Bearer {}", access))).to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 403);

    // forbidden: /configs
    let req = test::TestRequest::get().uri("/configs").insert_header(("Authorization", format!("Bearer {}", access))).to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 403);
}

#[actix_web::test]
async fn rbac_admin_can_access_configs_reports_logs() {
    dotenv::dotenv().ok();
    if let Ok(test_db) = std::env::var("TEST_DATABASE_URL") { std::env::set_var("DATABASE_URL", test_db); }
    std::env::set_var("ENABLE_REFRESH_COOKIE", "0");
    std::env::set_var("ALLOW_REFRESH_BODY", "1");
    std::env::set_var("JWT_SECRET", "dev_super_secret_change_me_32chars_min");
    std::env::set_var("JWT_ISS", "kairos.local");
    std::env::set_var("JWT_AUD", "kairos.frontend");

    let pool = backend::database::establish_connection();
    backend::database::ensure_migrations(&pool);

    let config = backend::config::AppConfig::from_env();
    let app = test::init_service(App::new()
        .app_data(web::Data::new(config.clone()))
        .app_data(web::Data::new(pool.clone()))
        .configure(|c| backend::routes::configure(c, &config))
    ).await;

    // Generar un token admin manual (sin entidad)
    let admin_access = backend::auth::jwt::create_token(&uuid::Uuid::new_v4().to_string(), "", "admin", &config).unwrap();
    let access = admin_access.access_token;

    for path in ["/configs", "/reports", "/logs"] {
        let req = test::TestRequest::get().uri(path).insert_header(("Authorization", format!("Bearer {}", access))).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "{} should be 200 for admin", path);
    }
}


#[actix_web::test]
async fn rbac_consumer_can_access_purchases_but_forbidden_on_lots_and_configs() {
    dotenv::dotenv().ok();
    if let Ok(test_db) = std::env::var("TEST_DATABASE_URL") { std::env::set_var("DATABASE_URL", test_db); }
    std::env::set_var("ENABLE_REFRESH_COOKIE", "0");
    std::env::set_var("ALLOW_REFRESH_BODY", "1");
    std::env::set_var("JWT_SECRET", "dev_super_secret_change_me_32chars_min");
    std::env::set_var("JWT_ISS", "kairos.local");
    std::env::set_var("JWT_AUD", "kairos.frontend");
    std::env::set_var("LOG_AUTH_EVENTS", "1");

    let pool = backend::database::establish_connection();
    backend::database::ensure_migrations(&pool);

    // limpiar
    {
        let mut conn = pool.get().unwrap();
        diesel::sql_query("TRUNCATE TABLE refresh_tokens, email_verification_tokens, password_reset_tokens, events, lots, producers, consumers CASCADE").execute(&mut conn).unwrap();
    }

    let config = backend::config::AppConfig::from_env();
    let app = test::init_service(App::new()
        .app_data(web::Data::new(config.clone()))
        .app_data(web::Data::new(pool.clone()))
        .configure(|c| backend::routes::configure(c, &config))
    ).await;

    // registrar consumer
    let req = test::TestRequest::post().uri("/auth/register_as").set_json(&json!({
        "role": "consumer",
        "full_name": "C1",
        "email": "c1@example.com",
        "password": "Secret123!"
    })).to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());

    // login único autodetectando rol
    let req = test::TestRequest::post().uri("/auth/login").set_json(&json!({"email":"c1@example.com","password":"Secret123!"})).to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    let body = test::read_body(resp).await;
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let access = v.get("access_token").and_then(|x| x.as_str()).unwrap().to_string();
    let claims = backend::auth::verify_token_strict(&access, &config).unwrap();
    assert_eq!(claims.role.to_ascii_lowercase(), "consumer");

    // allowed: /purchases/mine
    let req = test::TestRequest::get().uri("/purchases/mine").insert_header(("Authorization", format!("Bearer {}", access))).to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    // forbidden: /lots
    let req = test::TestRequest::get().uri("/lots").insert_header(("Authorization", format!("Bearer {}", access))).to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 403);

    // forbidden: /configs
    let req = test::TestRequest::get().uri("/configs").insert_header(("Authorization", format!("Bearer {}", access))).to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 403);

    // Verificar registro de rbac_denied en DB (conteo >= 1)
    {
        use backend::schema::auth_events::dsl as ae;
        use diesel::prelude::*;
        let mut conn = pool.get().unwrap();
        let count: i64 = ae::auth_events
            .filter(ae::event_type.eq("rbac_denied"))
            .count()
            .get_result(&mut conn)
            .unwrap_or(0);
        assert!(count >= 1, "Se esperaba al menos un evento rbac_denied");
    }
}


