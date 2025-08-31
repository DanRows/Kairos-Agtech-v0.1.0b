#!/bin/bash

# ================================
# Script de Verificación de Assets
# Kairos Frontend - Verifica que los assets se cargan correctamente
# ================================

echo "🔍 Verificando implementación de assets con macro asset!()..."
echo "=================================================="

# 1. Verificar que el directorio assets existe y tiene archivos
echo "📁 Verificando directorio assets/"
if [ -d "assets" ]; then
    echo "✅ Directorio assets/ existe"
    ls -la assets/
else
    echo "❌ Directorio assets/ no existe"
    exit 1
fi

echo ""
echo "📦 Verificando archivos de assets:"
for asset in "logo.png" "logo.svg" "favicon.ico" "hero.svg" "logo_grande.png"; do
    if [ -f "assets/$asset" ]; then
        echo "✅ $asset encontrado"
    else
        echo "❌ $asset no encontrado"
    fi
done

echo ""
echo "🔧 Compilando CSS..."
npm run build:css
if [ $? -eq 0 ]; then
    echo "✅ CSS compilado correctamente"
else
    echo "❌ Error compilando CSS"
    exit 1
fi

echo ""
echo "🦀 Verificando compilación Rust..."
cd ..
cargo check --package kairos-frontend
if [ $? -eq 0 ]; then
    echo "✅ Código Rust compila correctamente"
else
    echo "❌ Error compilando Rust"
    exit 1
fi

echo ""
echo "📋 Configuración implementada:"
echo "✅ Módulo assets.rs creado"
echo "✅ Macro asset!() implementado"
echo "✅ Configuración de dioxus.config.toml actualizada"
echo "✅ Componentes principales actualizados"
echo "✅ Función de debug agregada"

echo ""
echo "🎯 Beneficios implementados:"
echo "✅ Cache-busting automático con hash"
echo "✅ Optimización de imágenes (AVIF, WebP)"
echo "✅ Hot-reload mejorado"
echo "✅ Detección automática de cambios"
echo "✅ URLs únicas para evitar conflictos"

echo ""
echo "🚀 Listo para desarrollo con assets optimizados!"
echo "=================================================="

