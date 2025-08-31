module.exports = {
    // Configuración del servidor
    server: {
        port: 3001,
        host: 'localhost'
    },
    
    // Configuración del navegador
    browser: {
        headless: false,        // Cambiar a true para CI/CD
        slowMo: 100,           // Ralentizar acciones para debugging
        timeout: 30000,        // Timeout en milisegundos
        viewport: {
            width: 1280,
            height: 720
        }
    },
    
    // URLs de prueba
    urls: {
        // URLs de ejemplo para pruebas
        example: 'https://example.com',
        httpbin: 'https://httpbin.org/forms/post',
        
        // URLs de tu aplicación (ajustar según tu configuración)
        kairos: {
            base: 'http://localhost:8082',        // Ajusta al puerto de tu frontend
            login: 'http://localhost:8082/login',
            register: 'http://localhost:8082/register',
            dashboard: 'http://localhost:8082/dashboard'
        }
    },
    
    // Selectores CSS comunes
    selectors: {
        // Formularios
        forms: {
            email: 'input[name="email"], input[type="email"], #email',
            password: 'input[name="password"], input[type="password"], #password',
            submit: 'button[type="submit"], .submit-button, #submit',
            name: 'input[name="name"], input[name="username"], #name',
            confirmPassword: 'input[name="confirm_password"], input[name="password_confirmation"], #confirm-password'
        },
        
        // Navegación
        navigation: {
            header: '.header, .navbar, .nav-header',
            sidebar: '.sidebar, .nav-menu, .navigation',
            content: '.content, .main-content, .content-area',
            footer: '.footer, .site-footer'
        },
        
        // Dashboard
        dashboard: {
            title: '.dashboard-title, .page-title, h1',
            stats: '.stats, .metrics, .dashboard-stats',
            menu: '.menu, .nav-menu, .dashboard-menu'
        }
    },
    
    // Configuración de timeouts
    timeouts: {
        navigation: 10000,     // Navegación a página
        element: 5000,         // Esperar elemento
        action: 3000,          // Acción del usuario
        pageLoad: 5000         // Carga de página
    },
    
    // Configuración de logging
    logging: {
        verbose: true,         // Logs detallados
        saveScreenshots: false, // Guardar screenshots en errores
        saveVideos: false      // Guardar videos de las pruebas
    }
};
