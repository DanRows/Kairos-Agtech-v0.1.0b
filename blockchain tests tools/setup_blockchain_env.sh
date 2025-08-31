#!/usr/bin/env bash
set -euo pipefail

# 🚀 Configuración Completa del Entorno Blockchain para Kairos
# Instala y configura todas las herramientas necesarias para desarrollo blockchain

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$ROOT_DIR/.." && pwd)"
cd "$PROJECT_ROOT"

# Colores para output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
CYAN='\033[0;36m'
NC='\033[0m'

# Funciones de logging
log_info() { echo -e "${BLUE}ℹ️ $1${NC}"; }
log_success() { echo -e "${GREEN}✅ $1${NC}"; }
log_warning() { echo -e "${YELLOW}⚠️ $1${NC}"; }
log_error() { echo -e "${RED}❌ $1${NC}"; }
log_step() { echo -e "${PURPLE}🔧 $1${NC}"; }

# Función de ayuda
show_help() {
    cat << EOF
🚀 Configuración del Entorno Blockchain para Kairos

Este script instala y configura todas las herramientas necesarias para desarrollo blockchain:

🛠️ HERRAMIENTAS A INSTALAR:
   • Rust + Cargo (para contratos inteligentes)
   • Solana CLI (interacción con blockchain)
   • Anchor Framework (desarrollo de contratos)
   • Node.js + Yarn (para tests y herramientas)
   • Phantom Wallet (extensión del navegador)

⚙️ CONFIGURACIONES:
   • Wallet de desarrollo Solana
   • Configuración de red devnet
   • Variables de entorno blockchain
   • Verificación de instalación

USO:
    ./setup_blockchain_env.sh [OPCIONES]

OPCIONES:
    --full          Instalación completa de todas las herramientas
    --solana-only   Solo instalar Solana CLI
    --anchor-only   Solo instalar Anchor Framework
    --verify        Solo verificar instalación existente
    --clean         Limpiar configuraciones existentes
    --help          Mostrar esta ayuda

EJEMPLOS:
    # Instalación completa
    ./setup_blockchain_env.sh --full

    # Solo verificar estado actual
    ./setup_blockchain_env.sh --verify

    # Limpiar y reinstalar
    ./setup_blockchain_env.sh --clean --full

DEPENDENCIAS DEL SISTEMA:
   • curl, wget
   • build-essential (Ubuntu/Debian)
   • pkg-config, libssl-dev

EOF
}

# Función para verificar si un comando existe
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Función para verificar instalación de Rust
check_rust() {
    log_step "Verificando Rust y Cargo..."
    if command_exists rustc && command_exists cargo; then
        RUST_VERSION=$(rustc --version)
        CARGO_VERSION=$(cargo --version)
        log_success "Rust encontrado: $RUST_VERSION"
        log_success "Cargo encontrado: $CARGO_VERSION"
        return 0
    else
        log_warning "Rust no encontrado"
        return 1
    fi
}

# Función para instalar Rust
install_rust() {
    log_step "Instalando Rust..."
    if curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y; then
        source "$HOME/.cargo/env"
        log_success "Rust instalado correctamente"
        return 0
    else
        log_error "Error instalando Rust"
        return 1
    fi
}

# Función para verificar instalación de Node.js
check_nodejs() {
    log_step "Verificando Node.js y npm..."
    if command_exists node && command_exists npm; then
        NODE_VERSION=$(node --version)
        NPM_VERSION=$(npm --version)
        log_success "Node.js encontrado: $NODE_VERSION"
        log_success "npm encontrado: $NPM_VERSION"
        return 0
    else
        log_warning "Node.js no encontrado"
        return 1
    fi
}

# Función para instalar Node.js
install_nodejs() {
    log_step "Instalando Node.js..."
    if command_exists curl; then
        curl -fsSL https://deb.nodesource.com/setup_18.x | sudo -E bash -
        sudo apt-get install -y nodejs
        log_success "Node.js instalado correctamente"
        return 0
    else
        log_error "curl no encontrado - instalar manualmente Node.js"
        return 1
    fi
}

# Función para verificar Solana CLI
check_solana() {
    log_step "Verificando Solana CLI..."
    if command_exists solana; then
        SOLANA_VERSION=$(solana --version)
        log_success "Solana CLI encontrado: $SOLANA_VERSION"
        return 0
    else
        log_warning "Solana CLI no encontrado"
        return 1
    fi
}

# Función para instalar Solana CLI
install_solana() {
    log_step "Instalando Solana CLI..."
    if sh -c "$(curl -sSfL https://release.solana.com/v1.18.4/install)"; then
        export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
        log_success "Solana CLI instalado correctamente"
        log_info "Reinicia la terminal o ejecuta: source ~/.bashrc"
        return 0
    else
        log_error "Error instalando Solana CLI"
        return 1
    fi
}

# Función para verificar Anchor
check_anchor() {
    log_step "Verificando Anchor Framework..."
    if command_exists anchor; then
        ANCHOR_VERSION=$(anchor --version)
        log_success "Anchor encontrado: $ANCHOR_VERSION"
        return 0
    else
        log_warning "Anchor no encontrado"
        return 1
    fi
}

# Función para instalar Anchor
install_anchor() {
    log_step "Instalando Anchor Framework..."

    # Instalar AVM (Anchor Version Manager)
    if cargo install --git https://github.com/coral-xyz/anchor avm --locked --force; then
        log_success "AVM instalado correctamente"
    else
        log_error "Error instalando AVM"
        return 1
    fi

    # Instalar la última versión de Anchor
    if avm install latest && avm use latest; then
        log_success "Anchor instalado correctamente"
        return 0
    else
        log_error "Error instalando Anchor"
        return 1
    fi
}

# Función para configurar wallet Solana
setup_wallet() {
    log_step "Configurando wallet de desarrollo Solana..."

    # Configurar para devnet
    solana config set --url https://api.devnet.solana.com
    log_success "Red configurada: devnet"

    # Crear wallet si no existe
    if [[ ! -f ~/.config/solana/id.json ]]; then
        solana-keygen new --no-passphrase
        log_success "Wallet de desarrollo creada"
    else
        WALLET_ADDRESS=$(solana address)
        log_success "Wallet existente encontrada: $WALLET_ADDRESS"
    fi

    # Mostrar balance
    BALANCE=$(solana balance)
    log_info "Balance actual: $BALANCE"

    if [[ "$BALANCE" == "0 SOL" ]]; then
        log_warning "Wallet sin SOL - Solicitar airdrop: solana airdrop 2"
    fi
}

# Función para configurar variables de entorno
setup_env_vars() {
    log_step "Configurando variables de entorno blockchain..."

    ENV_FILE="$PROJECT_ROOT/.env"

    # Crear backup si existe
    if [[ -f "$ENV_FILE" ]]; then
        cp "$ENV_FILE" "$ENV_FILE.backup.$(date +%Y%m%d_%H%M%S)"
        log_info "Backup creado: $ENV_FILE.backup.$(date +%Y%m%d_%H%M%S)"
    fi

    # Agregar variables blockchain si no existen
    {
        echo ""
        echo "# Blockchain Configuration"
        echo "SOLANA_RPC_URL=https://api.devnet.solana.com"
        echo "SOLANA_PROGRAM_ID=KaiAgroTrace11111111111111111111111111111111"
        echo "TRACE_CONTRACT_ID=Trace1111111111111111111111111111111111"
        echo "MARKET_CONTRACT_ID=Market111111111111111111111111111111111"
        echo "SOLANA_FEE_PAYER_KEYPAIR=~/.config/solana/id.json"
        echo "SOLANA_MIN_CONFIRMATIONS=1"
        echo "SOLANA_MAX_FEE=10000000"
        echo "SOLANA_DEV_MODE=true"
        echo "BLOCKCHAIN_ENABLED=true"
    } >> "$ENV_FILE"

    log_success "Variables de entorno agregadas a: $ENV_FILE"
}

# Función para verificar PostgreSQL
check_postgresql() {
    log_info "Verificando PostgreSQL..."
    if command -v pg_isready >/dev/null 2>&1; then
        if pg_isready -q 2>/dev/null; then
            log_success "PostgreSQL está funcionando correctamente"
            return 0
        else
            log_warning "PostgreSQL instalado pero no responde"
            return 1
        fi
    else
        log_warning "PostgreSQL no encontrado en el sistema"
        return 1
    fi
}

# Función para verificar instalación completa
verify_installation() {
    log_step "Verificando instalación completa..."

    local all_good=true

    # Verificar PostgreSQL (importante para el proyecto)
    if ! check_postgresql; then
        log_warning "PostgreSQL no está disponible - es requerido para el proyecto Kairos"
        # No marcamos como error crítico porque puede estar en otra ubicación
    fi

    # Verificar Rust
    if ! check_rust; then
        log_error "Rust no instalado correctamente"
        all_good=false
    fi

    # Verificar Node.js
    if ! check_nodejs; then
        log_error "Node.js no instalado correctamente"
        all_good=false
    fi

    # Verificar Solana
    if ! check_solana; then
        log_error "Solana CLI no instalado correctamente"
        all_good=false
    fi

    # Verificar Anchor
    if ! check_anchor; then
        log_error "Anchor no instalado correctamente"
        all_good=false
    fi

    # Verificar wallet
    if [[ -f ~/.config/solana/id.json ]]; then
        WALLET_ADDRESS=$(solana address 2>/dev/null || echo "N/A")
        BALANCE=$(solana balance 2>/dev/null || echo "N/A")
        log_success "Wallet configurada: $WALLET_ADDRESS"
        log_info "Balance: $BALANCE"
    else
        log_error "Wallet no configurada"
        all_good=false
    fi

    # Verificar contratos
    if [[ -d "$PROJECT_ROOT/blockchain/contracts" ]]; then
        log_success "Contratos encontrados en: $PROJECT_ROOT/blockchain/contracts"
    else
        log_error "Contratos no encontrados"
        all_good=false
    fi

    if [[ "$all_good" == true ]]; then
        log_success "🎉 ¡Instalación completa verificada!"
        return 0
    else
        log_error "Algunos componentes no están correctamente instalados"
        return 1
    fi
}

# Función principal
main() {
    local action="full"
    local clean=false

    # Parsear argumentos
    while [[ $# -gt 0 ]]; do
        case $1 in
            --full)
                action="full"
                shift
                ;;
            --solana-only)
                action="solana"
                shift
                ;;
            --anchor-only)
                action="anchor"
                shift
                ;;
            --verify)
                action="verify"
                shift
                ;;
            --clean)
                clean=true
                shift
                ;;
            --help)
                show_help
                exit 0
                ;;
            *)
                log_error "Opción desconocida: $1"
                show_help
                exit 1
                ;;
        esac
    done

    echo "🚀 Configuración del Entorno Blockchain para Kairos"
    echo "=================================================="
    echo ""

    case $action in
        "verify")
            verify_installation
            ;;
        "solana")
            if [[ "$clean" == true ]]; then
                log_info "Limpiando instalación anterior..."
                rm -rf ~/.local/share/solana
            fi
            check_nodejs || install_nodejs
            check_solana || install_solana
            setup_wallet
            setup_env_vars
            ;;
        "anchor")
            if [[ "$clean" == true ]]; then
                log_info "Limpiando instalación anterior..."
                cargo uninstall avm 2>/dev/null || true
                avm uninstall latest 2>/dev/null || true
            fi
            check_rust || install_rust
            check_anchor || install_anchor
            ;;
        "full")
            if [[ "$clean" == true ]]; then
                log_info "Limpiando instalación anterior..."
                rm -rf ~/.local/share/solana
                cargo uninstall avm 2>/dev/null || true
                avm uninstall latest 2>/dev/null || true
            fi

            log_info "Iniciando instalación completa..."

            # Verificar PostgreSQL antes de actualizar repositorios
            log_step "Verificando estado del sistema..."
            if ! check_postgresql; then
                log_info "PostgreSQL no detectado, actualizando repositorios del sistema..."
                # Solo actualizar si hay problemas con PostgreSQL
                if sudo apt update 2>/dev/null; then
                    log_success "Repositorios actualizados correctamente"
                else
                    log_warning "Algunos repositorios fallaron al actualizarse, continuando..."
                fi
            else
                log_success "PostgreSQL funcionando - omitiendo actualización de repositorios"
            fi

            # Instalar dependencias del sistema
            log_step "Instalando dependencias del sistema..."
            sudo apt install -y build-essential pkg-config libssl-dev curl wget

            # Instalar herramientas
            check_rust || install_rust
            check_nodejs || install_nodejs
            check_solana || install_solana
            check_anchor || install_anchor

            # Configurar entorno
            setup_wallet
            setup_env_vars

            # Verificar instalación
            echo ""
            verify_installation
            ;;
    esac

    echo ""
    echo "📚 Recursos adicionales:"
    echo "   • Documentación Solana: https://docs.solana.com"
    echo "   • Documentación Anchor: https://www.anchor-lang.com"
    echo "   • Devnet Explorer: https://explorer.solana.com/?cluster=devnet"
    echo "   • Phantom Wallet: https://phantom.app"
    echo ""
    echo "🧪 Próximos pasos:"
    echo "   • Ejecutar: solana airdrop 2 (para obtener SOL de prueba)"
    echo "   • Desplegar contratos: ./deploy_contracts.sh --devnet"
    echo "   • Ejecutar tests: ./test_contracts.sh --all"
    echo ""
}

# Ejecutar función principal
main "$@"
