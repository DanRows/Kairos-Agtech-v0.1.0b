#!/bin/bash

# Script de configuración para entorno de desarrollo Anchor
# Este script configura todo lo necesario para desarrollar y desplegar contratos inteligentes

set -e

echo "🚀 Configurando entorno de desarrollo Anchor para Kairos..."

# Verificar si estamos en WSL o Linux
if [[ "$OSTYPE" == "linux-gnu"* ]]; then
    echo "✅ Detectado Linux/WSL"
else
    echo "❌ Este script está diseñado para Linux/WSL"
    exit 1
fi

# Instalar dependencias del sistema
echo "📦 Instalando dependencias del sistema..."
sudo apt update
sudo apt install -y build-essential pkg-config libssl-dev

# Instalar Rust si no está instalado
if ! command -v rustc &> /dev/null; then
    echo "📦 Instalando Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source $HOME/.cargo/env
else
    echo "✅ Rust ya está instalado"
fi

# Instalar Solana CLI
echo "📦 Instalando Solana CLI..."
sh -c "$(curl -sSfL https://release.solana.com/v1.18.4/install)"

# Agregar Solana al PATH
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"

# Instalar Anchor
echo "📦 Instalando Anchor..."
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
avm install latest
avm use latest

# Configurar Solana para devnet
echo "🔧 Configurando Solana para devnet..."
solana config set --url https://api.devnet.solana.com

# Crear wallet si no existe
if [ ! -f ~/.config/solana/id.json ]; then
    echo "🔑 Creando wallet de desarrollo..."
    solana-keygen new --no-passphrase
else
    echo "✅ Wallet ya existe"
fi

# Mostrar información de configuración
echo ""
echo "🎉 Configuración completada!"
echo ""
echo "📋 Información de configuración:"
echo "  - Solana CLI version: $(solana --version)"
echo "  - Anchor version: $(anchor --version)"
echo "  - Rust version: $(rustc --version)"
echo "  - Wallet address: $(solana address)"
echo "  - Balance: $(solana balance)"
echo ""
echo "📁 Directorios de contratos:"
echo "  - TraceContract: blockchain/contracts/trace_contract/"
echo "  - MarketContract: blockchain/contracts/market_contract/"
echo ""
echo "🚀 Para probar los contratos:"
echo "  1. cd blockchain/contracts/trace_contract"
echo "  2. anchor build"
echo "  3. anchor deploy"
echo ""
echo "💡 Tips:"
echo "  - Asegúrate de tener SOL en tu wallet para fees: solana airdrop 2"
echo "  - Para desarrollo local: anchor localnet"
echo "  - Para testear: anchor test"
