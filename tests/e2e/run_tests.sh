#!/bin/bash

echo "=== CONFIGURACIÓN DE PRUEBAS E2E CON PLAYWRIGHT ==="
echo ""

# Verificar si Node.js está instalado
if ! command -v node &> /dev/null; then
    echo "❌ Node.js no está instalado. Por favor instálalo primero."
    exit 1
fi

# Verificar si npm está instalado
if ! command -v npm &> /dev/null; then
    echo "❌ npm no está instalado. Por favor instálalo primero."
    exit 1
fi

echo "✅ Node.js y npm están instalados"
echo ""

# Verificar si las dependencias están instaladas
if [ ! -d "node_modules" ]; then
    echo "📦 Instalando dependencias..."
    npm install
    echo ""
fi

echo "🚀 Iniciando servidor de Playwright..."
echo "   El servidor se ejecutará en http://localhost:3001"
echo "   Presiona Ctrl+C para detener el servidor"
echo ""

# Iniciar el servidor de Playwright
node playwright_server.js
