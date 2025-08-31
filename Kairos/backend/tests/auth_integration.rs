use actix_web::{test, web, App};
use kairos_backend as backend;
use kairos_common::{RegisterProducerRequest, LoginRequest};
use serde_json::json;
use diesel::prelude::*;

#[actix_web::test]
async fn auth_flow_login_me_refresh_logout() {
    dotenv::dotenv().ok();
    if let Ok(test_db) = std::env::var("TEST_DATABASE_URL") { std::env::set_var("DATABASE_URL", test_db); }
    std::env::set_var("ENABLE_REFRESH_COOKIE", "0");
    std::env::set_var("ALLOW_REFRESH_BODY", "1");
    // Asegurar consistencia de JWT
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
    // Limpiar datos previos
    {
        let mut conn = pool.get().unwrap();
        diesel::sql_query("TRUNCATE TABLE refresh_tokens, email_verification_tokens, password_reset_tokens, events, lots, producers CASCADE")
            .execute(&mut conn).unwrap();
    }

    let email = "itests@example.com";
    let pass = "Secret123!";
    // Registro
    let register_data = RegisterProducerRequest {
        full_name: "ITest".to_string(),
        email: email.to_string(),
        password: pass.to_string(),
        farm_name: None,
        phone: None,
        language_preference: None,
    };
    let req = test::TestRequest::post().uri("/auth/register").set_json(&register_data).to_request();
    let resp = test::call_service(&app, req).await;
    if !resp.status().is_success() {
        let body = test::read_body(resp).await;
        panic!("/auth/me failed: {}", String::from_utf8_lossy(&body));
    }

    // Aprobar y verificar email directamente en DB
    {
        use backend::schema::producers::dsl as p;
        let mut conn = pool.get().unwrap();
        diesel::update(p::producers.filter(p::email.eq(email)))
            .set((p::email_verified.eq(true), p::is_active.eq(true), p::status.eq(backend::models::db_types::ProducerStatus::Approved)))
            .execute(&mut conn)
            .unwrap();
    }

    // Login
    let login_data = LoginRequest { email: email.to_string(), password: pass.to_string() };
    let req = test::TestRequest::post().uri("/auth/login").set_json(&login_data).to_request();
    let resp = test::call_service(&app, req).await;
    if !resp.status().is_success() {
        let body = test::read_body(resp).await;
        panic!("/auth/me failed: {}", String::from_utf8_lossy(&body));
    }
    let body = test::read_body(resp).await;
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let access = v.get("access_token").and_then(|x| x.as_str()).unwrap().to_string();
    let old_refresh = v.get("refresh_token").and_then(|x| x.as_str()).unwrap().to_string();

    // /auth/me
    let req = test::TestRequest::get().uri("/auth/me")
        .insert_header(("Authorization", format!("Bearer {}", access))).to_request();
    let resp = test::call_service(&app, req).await;
    if !resp.status().is_success() {
        let body = test::read_body(resp).await;
        panic!("/auth/me failed: {}", String::from_utf8_lossy(&body));
    }

    // refresh rotativo
    let req = test::TestRequest::post().uri("/auth/refresh").set_json(&json!({"refresh_token": old_refresh})).to_request();
    let resp = test::call_service(&app, req).await;
    if !resp.status().is_success() {
        let body = test::read_body(resp).await;
        panic!("/auth/refresh failed: {}", String::from_utf8_lossy(&body));
    }
    let body = test::read_body(resp).await;
    let v2: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let _new_refresh = v2.get("refresh_token").and_then(|x| x.as_str()).unwrap().to_string();

    // reuse detection (usar el viejo otra vez debe fallar y revocar todo)
    let req = test::TestRequest::post().uri("/auth/refresh").set_json(&json!({"refresh_token": old_refresh})).to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 401);

    // logout_all con Authorization
    let req = test::TestRequest::post().uri("/auth/logout_all")
        .insert_header(("Authorization", format!("Bearer {}", access))).to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
}

#[actix_web::test]
async fn verify_and_reset_flow_dev() {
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
    // Crear user manualmente para conocer su id
    let (user_id, email) = {
        use backend::schema::producers::dsl as p;
        let mut conn = pool.get().unwrap();
        let new = backend::models::producer::NewProducer {
            full_name: "VUser".to_string(),
            email: "verify@example.com".to_string(),
            password_hash: "$2y$12$CjM1W1b9z8Tq0V0YvH0KYeP1l7uPj5ZlY5o8o0w1u0p0p0p0p0p0.".to_string(), // dummy
            farm_name: None,
            phone: None,
            language_preference: backend::models::db_types::Language::Spanish,
            is_active: true,
            email_verified: false,
            status: backend::models::db_types::ProducerStatus::Pending,
        };
        let inserted: backend::models::producer::Producer = diesel::insert_into(backend::schema::producers::table)
            .values(&new)
            .get_result(&mut conn)
            .unwrap();
        (inserted.id, inserted.email)
    };

    // send_verification (dev) devuelve token
    let req = test::TestRequest::post().uri("/public/auth/send_verification").set_json(&json!({"user_id": user_id})).to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 202);
    let body = test::read_body(resp).await;
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let token = v.get("token").and_then(|x| x.as_str()).unwrap().to_string();

    // verify (dev)
    let req = test::TestRequest::post().uri("/public/auth/verify").set_json(&json!({"user_id": user_id, "token": token})).to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());

    // reset (dev): solicitar token
    let req = test::TestRequest::post().uri("/public/auth/forgot_password").set_json(&json!({"user_id": user_id})).to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 202);
    let body = test::read_body(resp).await;
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let reset_token = v.get("token").and_then(|x| x.as_str()).unwrap().to_string();

    // aplicar reset
    let req = test::TestRequest::post().uri("/public/auth/reset_password").set_json(&json!({"user_id": user_id, "token": reset_token, "new_password": "NewPass123!"})).to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
}


