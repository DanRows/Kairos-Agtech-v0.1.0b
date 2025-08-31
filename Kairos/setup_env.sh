#!/bin/bash

# ===============================================
# KAIROS - SETUP DE ENTORNO
# ===============================================
# Script para configurar el entorno de desarrollo

set -e

echo "🌱 Configurando entorno Kairos..."

# Verificar si existe .env
if [ -f ".env" ]; then
    echo "✅ Archivo .env ya existe"
else
    echo "📋 Creando .env desde template..."
    cp .env.example .env
    echo "✅ Archivo .env creado"
fi

# Verificar variables críticas
echo "🔍 Verificando configuración..."

# Verificar DATABASE_URL
if ! grep -q "DATABASE_URL=" .env; then
    echo "❌ DATABASE_URL no configurada en .env"
    exit 1
fi

# Verificar JWT_SECRET
if ! grep -q "JWT_SECRET=" .env; then
    echo "❌ JWT_SECRET no configurada en .env"
    exit 1
fi

# Verificar blockchain (opcional)
if grep -q "SOLANA_RPC_URL=" .env; then
    echo "✅ Configuración blockchain detectada"
else
    echo "⚠️  Configuración blockchain no detectada (opcional)"
fi

echo "🎯 Variables de entorno verificadas"

# Recordatorio de configuración adicional
echo ""
echo "📝 RECUERDA configurar:"
echo "   - PostgreSQL corriendo en localhost:5432"
echo "   - Base de datos 'kairos' creada"
echo "   - Usuario 'kairos' con permisos"
echo ""
echo "🚀 Para iniciar desarrollo:"
echo "   ./scripts/start_dev.sh"
echo ""
echo "🔗 Para blockchain (opcional):"
echo "   - Instalar Solana CLI: https://docs.solana.com/cli/install-solana-cli-tools"
echo "   - Configurar wallet: solana-keygen new"
echo ""

echo "✅ Setup completado!"
