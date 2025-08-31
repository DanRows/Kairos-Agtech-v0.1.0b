const express = require('express');
const { chromium } = require('playwright');
const config = require('./config');

const app = express();
const PORT = config.server.port;

// Middleware para analizar JSON
app.use(express.json());

// Estado global para la página del navegador
let browser = null;
let page = null;

// Inicializar el navegador
async function initializeBrowser() {
    try {
        browser = await chromium.launch({
            headless: config.browser.headless,
            slowMo: config.browser.slowMo
        });
        
        const context = await browser.newContext({
            viewport: config.browser.viewport
        });
        
        page = await context.newPage();
        page.setDefaultTimeout(config.browser.timeout);
        
        console.log('Navegador inicializado correctamente');
        console.log(`Configuración: headless=${config.browser.headless}, viewport=${config.browser.viewport.width}x${config.browser.viewport.height}`);
    } catch (error) {
        console.error('Error al inicializar el navegador:', error);
    }
}

// Endpoint para navegar a una URL
app.post('/navigate', async (req, res) => {
    try {
        const { url } = req.body;
        if (!url) {
            return res.status(400).json({ error: 'URL es requerida' });
        }
        
        if (!page) {
            await initializeBrowser();
        }
        
        await page.goto(url);
        res.json({ success: true, message: `Navegado a ${url}` });
    } catch (error) {
        res.status(500).json({ error: error.message });
    }
});

// Endpoint para hacer clic en un selector
app.post('/click', async (req, res) => {
    try {
        const { selector } = req.body;
        if (!selector) {
            return res.status(400).json({ error: 'Selector es requerido' });
        }
        
        if (!page) {
            return res.status(400).json({ error: 'Navegador no inicializado' });
        }
        
        await page.click(selector);
        res.json({ success: true, message: `Clic en ${selector}` });
    } catch (error) {
        res.status(500).json({ error: error.message });
    }
});

// Endpoint para rellenar un campo de texto
app.post('/fill', async (req, res) => {
    try {
        const { selector, text } = req.body;
        if (!selector || text === undefined) {
            return res.status(400).json({ error: 'Selector y texto son requeridos' });
        }
        
        if (!page) {
            return res.status(400).json({ error: 'Navegador no inicializado' });
        }
        
        await page.fill(selector, text);
        res.json({ success: true, message: `Campo ${selector} rellenado con "${text}"` });
    } catch (error) {
        res.status(500).json({ error: error.message });
    }
});

// Endpoint para obtener el texto de un selector
app.get('/text_content', async (req, res) => {
    try {
        const { selector } = req.query;
        if (!selector) {
            return res.status(400).json({ error: 'Selector es requerido' });
        }
        
        if (!page) {
            return res.status(400).json({ error: 'Navegador no inicializado' });
        }
        
        const text = await page.textContent(selector);
        res.json({ success: true, text: text || '' });
    } catch (error) {
        res.status(500).json({ error: error.message });
    }
});

// Endpoint para cerrar el navegador
app.post('/teardown', async (req, res) => {
    try {
        if (browser) {
            await browser.close();
            browser = null;
            page = null;
            console.log('Navegador cerrado correctamente');
        }
        res.json({ success: true, message: 'Navegador cerrado' });
    } catch (error) {
        res.status(500).json({ error: error.message });
    }
});

// Endpoint de estado
app.get('/status', (req, res) => {
    res.json({ 
        browserRunning: !!browser, 
        pageReady: !!page,
        message: 'Servidor de Playwright funcionando' 
    });
});

// Inicializar el navegador al arrancar
initializeBrowser();

// Arrancar el servidor
app.listen(PORT, () => {
    console.log(`Servidor de Playwright ejecutándose en http://localhost:${PORT}`);
    console.log('Endpoints disponibles:');
    console.log('  POST /navigate - Navegar a una URL');
    console.log('  POST /click - Hacer clic en un selector');
    console.log('  POST /fill - Rellenar un campo de texto');
    console.log('  GET  /text_content - Obtener texto de un selector');
    console.log('  POST /teardown - Cerrar el navegador');
    console.log('  GET  /status - Estado del servidor');
});
