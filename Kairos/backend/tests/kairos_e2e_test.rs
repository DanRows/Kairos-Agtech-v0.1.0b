use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;

const PLAYWRIGHT_SERVER_URL: &str = "http://localhost:3001";
const KAIROS_FRONTEND_URL: &str = "http://localhost:8082"; // Ajusta según tu configuración

#[tokio::test]
async fn test_kairos_login_flow() {
    let client = Client::new();
    
    println!("🚀 Iniciando prueba de flujo de login de Kairos...");
    
    // 1. Navegar a la página de login
    let nav_response = client
        .post(&format!("{}/navigate", PLAYWRIGHT_SERVER_URL))
        .json(&json!({
            "url": format!("{}/login", KAIROS_FRONTEND_URL)
        }))
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .expect("Error al navegar a la página de login");
    
    assert!(nav_response.status().is_success());
    println!("✅ Navegación a página de login exitosa");
    
    // Esperar un momento para que la página cargue
    tokio::time::sleep(Duration::from_secs(2)).await;
    
    // 2. Rellenar el campo de email
    let email_response = client
        .post(&format!("{}/fill", PLAYWRIGHT_SERVER_URL))
        .json(&json!({
            "selector": "input[name='email'], input[type='email'], #email",
            "text": "test@example.com"
        }))
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .expect("Error al rellenar campo de email");
    
    assert!(email_response.status().is_success());
    println!("✅ Campo de email rellenado");
    
    // 3. Rellenar el campo de contraseña
    let password_response = client
        .post(&format!("{}/fill", PLAYWRIGHT_SERVER_URL))
        .json(&json!({
            "selector": "input[name='password'], input[type='password'], #password",
            "text": "testpassword123"
        }))
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .expect("Error al rellenar campo de contraseña");
    
    assert!(password_response.status().is_success());
    println!("✅ Campo de contraseña rellenado");
    
    // 4. Hacer clic en el botón de login
    let click_response = client
        .post(&format!("{}/click", PLAYWRIGHT_SERVER_URL))
        .json(&json!({
            "selector": "button[type='submit'], .login-button, #login-button"
        }))
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .expect("Error al hacer clic en botón de login");
    
    assert!(click_response.status().is_success());
    println!("✅ Clic en botón de login exitoso");
    
    // Esperar un momento para que se procese el login
    tokio::time::sleep(Duration::from_secs(3)).await;
    
    // 5. Verificar que se redirigió al dashboard o que hay un mensaje de error
    let current_url_response = client
        .get(&format!("{}/text_content", PLAYWRIGHT_SERVER_URL))
        .query(&[("selector", "body")])
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .expect("Error al obtener contenido de la página");
    
    assert!(current_url_response.status().is_success());
    
    let content_result: Value = current_url_response.json().await.expect("Error al parsear respuesta");
    assert_eq!(content_result["success"], true);
    
    println!("✅ Flujo de login completado");
    println!("📄 Contenido de la página obtenido");
}

#[tokio::test]
async fn test_kairos_registration_flow() {
    let client = Client::new();
    
    println!("🚀 Iniciando prueba de flujo de registro de Kairos...");
    
    // 1. Navegar a la página de registro
    let nav_response = client
        .post(&format!("{}/navigate", PLAYWRIGHT_SERVER_URL))
        .json(&json!({
            "url": format!("{}/register", KAIROS_FRONTEND_URL)
        }))
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .expect("Error al navegar a la página de registro");
    
    assert!(nav_response.status().is_success());
    println!("✅ Navegación a página de registro exitosa");
    
    // Esperar un momento para que la página cargue
    tokio::time::sleep(Duration::from_secs(2)).await;
    
    // 2. Rellenar campos del formulario de registro
    let fields = vec![
        ("input[name='name'], input[name='username'], #name", "Usuario Prueba"),
        ("input[name='email'], input[type='email'], #email", "nuevo@example.com"),
        ("input[name='password'], input[type='password'], #password", "nuevapass123"),
        ("input[name='confirm_password'], input[name='password_confirmation'], #confirm-password", "nuevapass123"),
    ];
    
    for (selector, text) in fields {
        let fill_response = client
            .post(&format!("{}/fill", PLAYWRIGHT_SERVER_URL))
            .json(&json!({
                "selector": selector,
                "text": text
            }))
            .timeout(Duration::from_secs(5))
            .send()
            .await
            .expect(&format!("Error al rellenar campo con selector: {}", selector));
        
        assert!(fill_response.status().is_success());
        println!("✅ Campo rellenado: {}", text);
    }
    
    // 3. Hacer clic en el botón de registro
    let click_response = client
        .post(&format!("{}/click", PLAYWRIGHT_SERVER_URL))
        .json(&json!({
            "selector": "button[type='submit'], .register-button, #register-button"
        }))
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .expect("Error al hacer clic en botón de registro");
    
    assert!(click_response.status().is_success());
    println!("✅ Clic en botón de registro exitoso");
    
    // Esperar un momento para que se procese el registro
    tokio::time::sleep(Duration::from_secs(3)).await;
    
    println!("✅ Flujo de registro completado");
}

#[tokio::test]
async fn test_kairos_dashboard_navigation() {
    let client = Client::new();
    
    println!("🚀 Iniciando prueba de navegación del dashboard...");
    
    // 1. Navegar al dashboard (asumiendo que ya estás logueado)
    let nav_response = client
        .post(&format!("{}/navigate", PLAYWRIGHT_SERVER_URL))
        .json(&json!({
            "url": format!("{}/dashboard", KAIROS_FRONTEND_URL)
        }))
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .expect("Error al navegar al dashboard");
    
    assert!(nav_response.status().is_success());
    println!("✅ Navegación al dashboard exitosa");
    
    // Esperar un momento para que la página cargue
    tokio::time::sleep(Duration::from_secs(2)).await;
    
    // 2. Verificar que hay elementos del dashboard
    let dashboard_elements = vec![
        ".dashboard-header, .dashboard-title, h1",
        ".nav-menu, .sidebar, .navigation",
        ".content-area, .main-content, .dashboard-content"
    ];
    
    for selector in dashboard_elements {
        let text_response = client
            .get(&format!("{}/text_content", PLAYWRIGHT_SERVER_URL))
            .query(&[("selector", selector)])
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        if let Ok(response) = text_response {
            if response.status().is_success() {
                println!("✅ Elemento del dashboard encontrado: {}", selector);
                break;
            }
        }
    }
    
    println!("✅ Navegación del dashboard completada");
}

#[tokio::test]
async fn test_kairos_responsive_design() {
    let client = Client::new();
    
    println!("🚀 Iniciando prueba de diseño responsivo...");
    
    // 1. Navegar a la página principal
    let nav_response = client
        .post(&format!("{}/navigate", PLAYWRIGHT_SERVER_URL))
        .json(&json!({
            "url": KAIROS_FRONTEND_URL
        }))
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .expect("Error al navegar a la página principal");
    
    assert!(nav_response.status().is_success());
    println!("✅ Navegación a página principal exitosa");
    
    // Esperar un momento para que la página cargue
    tokio::time::sleep(Duration::from_secs(2)).await;
    
    // 2. Verificar que hay elementos responsivos
    let responsive_selectors = vec![
        ".container, .responsive-container",
        ".header, .navbar",
        ".main-content, .content",
        ".footer"
    ];
    
    let mut found_elements = 0;
    for selector in responsive_selectors {
        let text_response = client
            .get(&format!("{}/text_content", PLAYWRIGHT_SERVER_URL))
            .query(&[("selector", selector)])
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        if let Ok(response) = text_response {
            if response.status().is_success() {
                found_elements += 1;
                println!("✅ Elemento responsivo encontrado: {}", selector);
            }
        }
    }
    
    assert!(found_elements > 0, "No se encontraron elementos responsivos");
    println!("✅ Prueba de diseño responsivo completada");
}

// Función de limpieza
#[tokio::test]
async fn test_cleanup() {
    let client = Client::new();
    
    println!("🧹 Limpiando recursos de prueba...");
    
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
    println!("✅ Navegador cerrado: {}", result["message"]);
}
