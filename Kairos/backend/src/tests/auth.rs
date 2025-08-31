// TODO: Añadir pruebas de RBAC específicas por rol en Fase 2
use actix_web::{test};
use kairos_common::{RegisterProducerRequest, LoginRequest};
use crate::tests::{setup_test_app, cleanup_test_data};
use serde_json::json;

#[actix_rt::test]
async fn test_register_and_login() {
    let (app, pool) = setup_test_app();
    
    // Datos de prueba
    let register_data = RegisterProducerRequest {
        full_name: "Test Producer".to_string(),
        email: "test@example.com".to_string(),
        password: "Test123!".to_string(),
        farm_name: Some("Test Farm".to_string()),
        phone: Some("+1234567890".to_string()),
        language_preference: "es".to_string(),
    };

    // Probar registro
    let resp = test::TestRequest::post()
        .uri("/auth/register")
        .set_json(&register_data)
        .send_request(&app)
        .await;

    assert!(resp.status().is_success());

    // Probar login
    let login_data = LoginRequest {
        email: "test@example.com".to_string(),
        password: "Test123!".to_string(),
    };

    let resp = test::TestRequest::post()
        .uri("/auth/login")
        .set_json(&login_data)
        .send_request(&app)
        .await;

    assert!(resp.status().is_success());

    // Verificar respuesta de login
    let body = test::read_body(resp).await;
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    
    assert!(json["access_token"].is_string());
    assert_eq!(json["token_type"], "Bearer");

    cleanup_test_data(&pool);
}

#[actix_rt::test]
async fn test_register_duplicate_email() {
    let (app, pool) = setup_test_app();
    
    // Registrar primer usuario
    let register_data = RegisterProducerRequest {
        full_name: "Test Producer".to_string(),
        email: "test@example.com".to_string(),
        password: "Test123!".to_string(),
        farm_name: Some("Test Farm".to_string()),
        phone: Some("+1234567890".to_string()),
        language_preference: "es".to_string(),
    };

    let resp = test::TestRequest::post()
        .uri("/auth/register")
        .set_json(&register_data)
        .send_request(&app)
        .await;

    assert!(resp.status().is_success());

    // Intentar registrar usuario con mismo email
    let resp = test::TestRequest::post()
        .uri("/auth/register")
        .set_json(&register_data)
        .send_request(&app)
        .await;

    assert!(resp.status().is_client_error());
    assert_eq!(resp.status(), 400);

    cleanup_test_data(&pool);
}

#[actix_rt::test]
async fn test_login_invalid_credentials() {
    let (app, pool) = setup_test_app();
    
    // Registrar usuario
    let register_data = RegisterProducerRequest {
        full_name: "Test Producer".to_string(),
        email: "test@example.com".to_string(),
        password: "Test123!".to_string(),
        farm_name: Some("Test Farm".to_string()),
        phone: Some("+1234567890".to_string()),
        language_preference: "es".to_string(),
    };

    let resp = test::TestRequest::post()
        .uri("/api/v1/auth/register")
        .set_json(&register_data)
        .send_request(&app)
        .await;

    assert!(resp.status().is_success());

    // Intentar login con contraseña incorrecta
    let login_data = LoginRequest {
        email: "test@example.com".to_string(),
        password: "WrongPassword123!".to_string(),
    };

    let resp = test::TestRequest::post()
        .uri("/auth/login")
        .set_json(&login_data)
        .send_request(&app)
        .await;

    assert!(resp.status().is_client_error());
    assert_eq!(resp.status(), 401);

    cleanup_test_data(&pool);
} 