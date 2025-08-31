# Pruebas End-to-End con Playwright y Rust

Este directorio contiene la configuración para ejecutar pruebas end-to-end (E2E) usando Playwright para automatización del navegador y Rust para las pruebas.

## Estructura del Proyecto

```
tests/e2e/
├── playwright_server.js    # Servidor Node.js con Playwright
├── run_tests.sh           # Script para Linux/Mac
├── run_tests.bat          # Script para Windows
├── package.json           # Dependencias de Node.js
├── node_modules/          # Dependencias instaladas
└── README.md              # Este archivo
```

## Requisitos Previos

1. **Node.js** (versión 14 o superior)
2. **npm** (incluido con Node.js)
3. **Rust** (con Cargo)
4. **Navegador Chrome/Chromium** (para Playwright)

## Instalación

### 1. Instalar Dependencias de Node.js

```bash
cd tests/e2e
npm install
```

### 2. Verificar Dependencias de Rust

Las dependencias necesarias ya están configuradas en `Kairos/backend/Cargo.toml`:

```toml
[dev-dependencies]
reqwest = { version = "0.12", features = ["json", "rustls-tls"] }
tokio = { version = "1.37", features = ["full"] }
serde_json = "1.0"
```

## Uso

### Paso 1: Iniciar el Servidor de Playwright

**En Linux/Mac:**
```bash
cd tests/e2e
./run_tests.sh
```

**En Windows:**
```cmd
cd tests\e2e
run_tests.bat
```

**Manualmente:**
```bash
cd tests/e2e
node playwright_server.js
```

El servidor se ejecutará en `http://localhost:3001` y mostrará un navegador Chrome.

### Paso 2: Ejecutar las Pruebas de Rust

En otra terminal, desde el directorio raíz del proyecto:

```bash
cd Kairos/backend
cargo test --test e2e_test
```

## Endpoints del Servidor

El servidor de Playwright expone los siguientes endpoints:

- `POST /navigate` - Navegar a una URL
- `POST /click` - Hacer clic en un selector CSS
- `POST /fill` - Rellenar un campo de texto
- `GET /text_content` - Obtener el texto de un selector
- `POST /teardown` - Cerrar el navegador
- `GET /status` - Estado del servidor

## Ejemplos de Uso

### Navegar a una página
```bash
curl -X POST http://localhost:3001/navigate \
  -H "Content-Type: application/json" \
  -d '{"url": "https://example.com"}'
```

### Hacer clic en un botón
```bash
curl -X POST http://localhost:3001/click \
  -H "Content-Type: application/json" \
  -d '{"selector": "button[type=submit]"}'
```

### Rellenar un formulario
```bash
curl -X POST http://localhost:3001/fill \
  -H "Content-Type: application/json" \
  -d '{"selector": "input[name=username]", "text": "usuario123"}'
```

## Pruebas Incluidas

El archivo `Kairos/backend/tests/e2e_test.rs` incluye:

1. **test_basic_navigation** - Verifica que el servidor esté funcionando
2. **test_navigate_to_url** - Prueba la navegación a URLs
3. **test_get_page_title** - Obtiene contenido de texto de la página
4. **test_fill_form_field** - Rellena campos de formulario
5. **test_click_element** - Hace clic en elementos
6. **test_complete_workflow** - Flujo completo de prueba
7. **test_teardown** - Limpieza y cierre del navegador

## Personalización

### Agregar Nuevas Pruebas

1. Agrega nuevas funciones de prueba en `e2e_test.rs`
2. Usa `#[tokio::test]` para funciones asíncronas
3. Utiliza los endpoints del servidor de Playwright

### Modificar el Servidor

Edita `playwright_server.js` para:
- Agregar nuevos endpoints
- Modificar la configuración del navegador
- Agregar funcionalidades adicionales

## Solución de Problemas

### Error: "No se pudo conectar al servidor"
- Verifica que el servidor esté ejecutándose en el puerto 3001
- Asegúrate de que no haya otro proceso usando ese puerto

### Error: "Navegador no inicializado"
- El navegador puede haberse cerrado inesperadamente
- Reinicia el servidor de Playwright

### Error: "Timeout"
- Aumenta los timeouts en las pruebas
- Verifica la conectividad a internet
- Considera usar `headless: true` para pruebas en CI

## Configuración para CI/CD

Para ejecutar en entornos sin interfaz gráfica:

```javascript
// En playwright_server.js, cambiar:
browser = await chromium.launch({ headless: true });
```

## Recursos Adicionales

- [Documentación de Playwright](https://playwright.dev/)
- [Documentación de reqwest](https://docs.rs/reqwest/)
- [Guía de pruebas de Rust](https://doc.rust-lang.org/book/ch11-00-testing.html)
