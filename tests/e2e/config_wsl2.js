module.exports = {
    ...require('./config'),
    browser: {
        ...require('./config').browser,
        headless: true,  // Siempre headless en WSL2
        args: [
            '--no-sandbox',
            '--disable-setuid-sandbox',
            '--disable-dev-shm-usage',
            '--disable-gpu',
            '--no-first-run',
            '--no-zygote',
            '--single-process',
            '--disable-extensions',
            '--disable-plugins'
        ]
    }
};
