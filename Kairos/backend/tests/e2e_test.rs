use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;

const PLAYWRIGHT_SERVER_URL: &str = "http://localhost:3001";

#[tokio::test]
async fn test_basic_navigation() {
    let client = Client::new();
    
    // Verificar que el servidor esté funcionando
    let status_response = client
        .get(&format!("{}/status", PLAYWRIGHT_SERVER_URL))
        .timeout(Duration::from_secs(5))
        .send()
        .await;
    
    match status_response {
        Ok(response) => {
            assert!(response.status().is_success());
            println!("Servidor de Playwright está funcionando");
        }
        Err(e) => {
            panic!("No se pudo conectar al servidor de Playwright: {}", e);
        }
    }
}

#[tokio::test]
async fn test_navigate_to_url() {
    let client = Client::new();
    
    // Navegar a una URL de prueba
    let response = client
        .post(&format!("{}/navigate", PLAYWRIGHT_SERVER_URL))
        .json(&json!({
            "url": "https://example.com"
        }))
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .expect("Error al enviar petición de navegación");
    
    assert!(response.status().is_success());
    
    let result: Value = response.json().await.expect("Error al parsear respuesta");
    assert_eq!(result["success"], true);
    println!("Navegación exitosa: {}", result["message"]);
}

#[tokio::test]
async fn test_get_page_title() {
    let client = Client::new();
    
    // Obtener el título de la página
    let response = client
        .get(&format!("{}/text_content", PLAYWRIGHT_SERVER_URL))
        .query(&[("selector", "h1")])
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .expect("Error al obtener contenido de texto");
    
    assert!(response.status().is_success());
    
    let result: Value = response.json().await.expect("Error al parsear respuesta");
    assert_eq!(result["success"], true);
    println!("Contenido del título: {}", result["text"]);
}

#[tokio::test]
async fn test_fill_form_field() {
    let client = Client::new();
    
    // Rellenar un campo de formulario
    let response = client
        .post(&format!("{}/fill", PLAYWRIGHT_SERVER_URL))
        .json(&json!({
            "selector": "input[name='q']",
            "text": "test query"
        }))
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .expect("Error al rellenar campo");
    
    assert!(response.status().is_success());
    
    let result: Value = response.json().await.expect("Error al parsear respuesta");
    assert_eq!(result["success"], true);
    println!("Campo rellenado: {}", result["message"]);
}

#[tokio::test]
async fn test_click_element() {
    let client = Client::new();
    
    // Hacer clic en un elemento
    let response = client
        .post(&format!("{}/click", PLAYWRIGHT_SERVER_URL))
        .json(&json!({
            "selector": "input[type='submit']"
        }))
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .expect("Error al hacer clic");
    
    assert!(response.status().is_success());
    
    let result: Value = response.json().await.expect("Error al parsear respuesta");
    assert_eq!(result["success"], true);
    println!("Clic exitoso: {}", result["message"]);
}

#[tokio::test]
async fn test_complete_workflow() {
    let client = Client::new();
    
    // Flujo completo de prueba
    println!("Iniciando flujo completo de prueba...");
    
    // 1. Navegar a una página
    let nav_response = client
        .post(&format!("{}/navigate", PLAYWRIGHT_SERVER_URL))
        .json(&json!({
            "url": "https://httpbin.org/forms/post"
        }))
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .expect("Error en navegación");
    
    assert!(nav_response.status().is_success());
    
    // 2. Rellenar un campo
    let fill_response = client
        .post(&format!("{}/fill", PLAYWRIGHT_SERVER_URL))
        .json(&json!({
            "selector": "input[name='custname']",
            "text": "Usuario de Prueba"
        }))
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .expect("Error al rellenar campo");
    
    assert!(fill_response.status().is_success());
    
    // 3. Verificar que el campo se rellenó
    let text_response = client
        .get(&format!("{}/text_content", PLAYWRIGHT_SERVER_URL))
        .query(&[("selector", "input[name='custname']")])
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .expect("Error al obtener contenido");
    
    assert!(text_response.status().is_success());
    
    let text_result: Value = text_response.json().await.expect("Error al parsear respuesta");
    assert_eq!(text_result["success"], true);
    
    println!("Flujo completo completado exitosamente");
}

// Función de limpieza que se ejecuta al final de todas las pruebas
#[tokio::test]
async fn test_teardown() {
    let client = Client::new();
    
    // Cerrar el navegador
    let response = client
        .post(&format!("{}/teardown", PLAYWRIGHT_SERVER_URL))
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .expect("Error al cerrar navegador");
    
    assert!(response.status().is_success());
    
    let result: Value = response.json().await.expect("Error al parsear respuesta");
    assert_eq!(result["success"], true);
    println!("Navegador cerrado: {}", result["message"]);
}
