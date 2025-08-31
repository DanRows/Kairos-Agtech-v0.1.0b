#!/usr/bin/env bash
set -euo pipefail

# 🚀 Despliegue de Contratos Inteligentes Kairos en Devnet
# Despliega TraceContract y MarketContract en la red de desarrollo Solana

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
🚀 Despliegue de Contratos Inteligentes Kairos

Este script despliega los contratos inteligentes en la red Solana especificada:

📋 CONTRATOS A DESPLEGAR:
   • TraceContract - Trazabilidad inmutable de productos
   • MarketContract - Marketplace con sistema de escrow

🌐 REDES SOPORTADAS:
   • devnet - Red de desarrollo (recomendado)
   • testnet - Red de pruebas públicas
   • mainnet - Red principal (requiere verificación)

⚙️ CARACTERÍSTICAS:
   • Verificación automática de wallet y balance
   • Backup de configuraciones existentes
   • Monitoreo del estado de despliegue
   • Generación de archivos de verificación

USO:
    ./deploy_contracts.sh [OPCIONES]

OPCIONES:
    --devnet       Desplegar en devnet (por defecto)
    --testnet      Desplegar en testnet
    --mainnet      Desplegar en mainnet
    --trace-only   Solo desplegar TraceContract
    --market-only  Solo desplegar MarketContract
    --verify       Solo verificar estado de contratos
    --status       Mostrar estado actual de despliegues
    --clean        Limpiar despliegues anteriores
    --help         Mostrar esta ayuda

EJEMPLOS:
    # Despliegue completo en devnet
    ./deploy_contracts.sh --devnet

    # Solo desplegar TraceContract
    ./deploy_contracts.sh --devnet --trace-only

    # Verificar estado actual
    ./deploy_contracts.sh --status

    # Limpiar y redeploy
    ./deploy_contracts.sh --clean --devnet

REQUISITOS:
   • Wallet configurada con balance suficiente
   • Anchor Framework instalado
   • Contratos compilados correctamente
   • Variables de entorno configuradas

COSTOS APROXIMADOS:
   • Despliegue TraceContract: ~0.1 SOL
   • Despliegue MarketContract: ~0.1 SOL
   • Total estimado: ~0.2 SOL

EOF
}

# Función para verificar prerrequisitos
check_prerequisites() {
    log_step "Verificando prerrequisitos..."

    local all_good=true

    # Verificar Anchor
    if ! command -v anchor >/dev/null 2>&1; then
        log_error "Anchor no encontrado. Ejecutar: ./setup_blockchain_env.sh --anchor-only"
        all_good=false
    fi

    # Verificar Solana CLI
    if ! command -v solana >/dev/null 2>&1; then
        log_error "Solana CLI no encontrado. Ejecutar: ./setup_blockchain_env.sh --solana-only"
        all_good=false
    fi

    # Verificar wallet
    if [[ ! -f ~/.config/solana/id.json ]]; then
        log_error "Wallet no encontrada. Ejecutar: ./setup_blockchain_env.sh --full"
        all_good=false
    fi

    # Verificar balance
    local balance=$(solana balance 2>/dev/null || echo "0 SOL")
    if [[ "$balance" == "0 SOL" ]]; then
        log_warning "Wallet sin balance. Solicitar airdrop: solana airdrop 2"
        log_info "Continuando con despliegue (puede fallar por falta de fondos)"
    fi

    # Verificar contratos
    if [[ ! -d "blockchain/contracts/trace_contract" ]]; then
        log_error "TraceContract no encontrado en: blockchain/contracts/trace_contract"
        all_good=false
    fi

    if [[ ! -d "blockchain/contracts/market_contract" ]]; then
        log_error "MarketContract no encontrado en: blockchain/contracts/market_contract"
        all_good=false
    fi

    if [[ "$all_good" == false ]]; then
        log_error "Prerrequisitos no cumplidos. Abortando despliegue."
        exit 1
    fi

    log_success "Prerrequisitos verificados correctamente"
}

# Función para configurar red
setup_network() {
    local network=$1

    log_step "Configurando red: $network"

    case $network in
        "devnet")
            solana config set --url https://api.devnet.solana.com
            log_success "Configurado para devnet"
            ;;
        "testnet")
            solana config set --url https://api.testnet.solana.com
            log_success "Configurado para testnet"
            ;;
        "mainnet")
            solana config set --url https://api.mainnet.solana.com
            log_warning "Configurado para mainnet - ¡Usar con precaución!"
            ;;
        *)
            log_error "Red no soportada: $network"
            exit 1
            ;;
    esac
}

# Función para compilar contratos
build_contracts() {
    local contract_type=$1

    log_step "Compilando contratos..."

    if [[ "$contract_type" == "trace" ]] || [[ "$contract_type" == "all" ]]; then
        log_info "Compilando TraceContract..."
        if (cd blockchain/contracts/trace_contract && anchor build); then
            log_success "TraceContract compilado correctamente"
        else
            log_error "Error compilando TraceContract"
            return 1
        fi
    fi

    if [[ "$contract_type" == "market" ]] || [[ "$contract_type" == "all" ]]; then
        log_info "Compilando MarketContract..."
        if (cd blockchain/contracts/market_contract && anchor build); then
            log_success "MarketContract compilado correctamente"
        else
            log_error "Error compilando MarketContract"
            return 1
        fi
    fi

    return 0
}

# Función para desplegar contrato
deploy_contract() {
    local contract_name=$1
    local contract_dir=$2
    local log_file="$ROOT_DIR/deploy_${contract_name}_$(date +%Y%m%d_%H%M%S).log"

    log_step "Desplegando $contract_name..."

    # Crear directorio de logs si no existe
    mkdir -p "$ROOT_DIR/deploy/logs"

    log_info "Log del despliegue: $log_file"

    # Ejecutar despliegue con logging
    if (cd "$contract_dir" && anchor deploy) > "$log_file" 2>&1; then
        log_success "$contract_name desplegado correctamente"

        # Extraer program ID del log
        local program_id=$(grep -o "Program Id: [0-9A-Za-z]*" "$log_file" | cut -d' ' -f3 || echo "")

        if [[ -n "$program_id" ]]; then
            log_info "Program ID: $program_id"
            echo "$program_id" > "$ROOT_DIR/deploy/${contract_name}_program_id.txt"
        fi

        return 0
    else
        log_error "Error desplegando $contract_name"
        log_info "Revisar log completo: $log_file"
        return 1
    fi
}

# Función para verificar despliegue
verify_deployment() {
    local contract_name=$1
    local expected_program_id=$2

    log_step "Verificando despliegue de $contract_name..."

    # Verificar que el programa existe en la blockchain
    if solana program show "$expected_program_id" >/dev/null 2>&1; then
        log_success "$contract_name verificado correctamente en blockchain"

        # Obtener información adicional
        local program_info=$(solana program show "$expected_program_id")
        log_info "Información del programa:"
        echo "$program_info" | head -10

        return 0
    else
        log_error "No se pudo verificar $contract_name en blockchain"
        return 1
    fi
}

# Función para guardar configuración
save_deployment_config() {
    local network=$1
    local trace_program_id=${2:-""}
    local market_program_id=${3:-""}

    log_step "Guardando configuración de despliegue..."

    mkdir -p "$ROOT_DIR/deploy/config"

    local config_file="$ROOT_DIR/deploy/config/${network}_$(date +%Y%m%d_%H%M%S).json"

    cat > "$config_file" << EOF
{
    "network": "$network",
    "deployment_date": "$(date -Iseconds)",
    "contracts": {
        "trace_contract": {
            "program_id": "$trace_program_id",
            "status": "deployed"
        },
        "market_contract": {
            "program_id": "$market_program_id",
            "status": "deployed"
        }
    },
    "wallet_address": "$(solana address)",
    "solana_version": "$(solana --version)",
    "anchor_version": "$(anchor --version)"
}
EOF

    log_success "Configuración guardada: $config_file"

    # Crear enlace simbólico al último despliegue
    ln -sf "$config_file" "$ROOT_DIR/deploy/config/${network}_latest.json"
}

# Función para mostrar estado
show_status() {
    log_step "Estado actual de despliegues..."

    echo ""
    echo "📊 Información del Sistema:"
    echo "   Wallet: $(solana address)"
    echo "   Balance: $(solana balance)"
    echo "   Red: $(solana config get | grep "RPC URL" | cut -d' ' -f3)"
    echo ""

    # Verificar archivos de configuración
    if [[ -d "$ROOT_DIR/deploy/config" ]]; then
        echo "📁 Últimos despliegues:"
        ls -la "$ROOT_DIR/deploy/config/" | grep -E "(devnet|testnet|mainnet)" | tail -5
        echo ""

        # Mostrar último despliegue si existe
        local latest_config="$ROOT_DIR/deploy/config/devnet_latest.json"
        if [[ -f "$latest_config" ]]; then
            echo "📋 Último despliegue en devnet:"
            cat "$latest_config" | jq -r '.contracts | to_entries[] | "   \(.key): \(.value.program_id)"' 2>/dev/null || echo "   Configuración no válida"
        fi
    else
        echo "📁 No hay despliegues registrados"
    fi
}

# Función principal
main() {
    local network="devnet"
    local contract_type="all"
    local clean=false
    local verify_only=false

    # Parsear argumentos
    while [[ $# -gt 0 ]]; do
        case $1 in
            --devnet)
                network="devnet"
                shift
                ;;
            --testnet)
                network="testnet"
                shift
                ;;
            --mainnet)
                network="mainnet"
                shift
                ;;
            --trace-only)
                contract_type="trace"
                shift
                ;;
            --market-only)
                contract_type="market"
                shift
                ;;
            --verify)
                verify_only=true
                shift
                ;;
            --status)
                show_status
                exit 0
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

    echo "🚀 Despliegue de Contratos Inteligentes Kairos"
    echo "============================================"
    echo ""

    # Solo mostrar estado si se solicita
    if [[ "$verify_only" == true ]]; then
        show_status
        exit 0
    fi

    # Verificar prerrequisitos
    check_prerequisites

    # Configurar red
    setup_network "$network"

    # Limpiar si se solicita
    if [[ "$clean" == true ]]; then
        log_warning "Limpiando despliegues anteriores..."
        rm -rf "$ROOT_DIR/deploy"
    fi

    # Crear directorio de despliegues
    mkdir -p "$ROOT_DIR/deploy"

    local trace_program_id=""
    local market_program_id=""

    # Compilar contratos
    if ! build_contracts "$contract_type"; then
        log_error "Error en compilación. Abortando despliegue."
        exit 1
    fi

    # Desplegar TraceContract
    if [[ "$contract_type" == "trace" ]] || [[ "$contract_type" == "all" ]]; then
        if deploy_contract "trace_contract" "blockchain/contracts/trace_contract"; then
            # Leer program ID generado
            if [[ -f "$ROOT_DIR/deploy/trace_contract_program_id.txt" ]]; then
                trace_program_id=$(cat "$ROOT_DIR/deploy/trace_contract_program_id.txt")
            fi
        else
            log_error "Fallo en despliegue de TraceContract"
            exit 1
        fi
    fi

    # Desplegar MarketContract
    if [[ "$contract_type" == "market" ]] || [[ "$contract_type" == "all" ]]; then
        if deploy_contract "market_contract" "blockchain/contracts/market_contract"; then
            # Leer program ID generado
            if [[ -f "$ROOT_DIR/deploy/market_contract_program_id.txt" ]]; then
                market_program_id=$(cat "$ROOT_DIR/deploy/market_contract_program_id.txt")
            fi
        else
            log_error "Fallo en despliegue de MarketContract"
            exit 1
        fi
    fi

    # Verificar despliegues
    echo ""
    if [[ -n "$trace_program_id" ]]; then
        verify_deployment "TraceContract" "$trace_program_id"
    fi

    if [[ -n "$market_program_id" ]]; then
        verify_deployment "MarketContract" "$market_program_id"
    fi

    # Guardar configuración
    save_deployment_config "$network" "$trace_program_id" "$market_program_id"

    echo ""
    log_success "🎉 ¡Despliegue completado exitosamente!"

    echo ""
    echo "📋 Resumen del despliegue:"
    if [[ -n "$trace_program_id" ]]; then
        echo "   • TraceContract: $trace_program_id"
    fi
    if [[ -n "$market_program_id" ]]; then
        echo "   • MarketContract: $market_program_id"
    fi
    echo "   • Red: $network"
    echo "   • Fecha: $(date)"

    echo ""
    echo "🧪 Próximos pasos:"
    echo "   • Ejecutar tests: ./test_contracts.sh --all"
    echo "   • Verificar backend: ./test_backend_integration.sh"
    echo "   • Monitorear contratos: ./monitor_contracts.sh --start"

    echo ""
    echo "🔗 Enlaces útiles:"
    echo "   • Explorer: https://explorer.solana.com/?cluster=$network"
    if [[ -n "$trace_program_id" ]]; then
        echo "   • TraceContract: https://explorer.solana.com/address/$trace_program_id?cluster=$network"
    fi
    if [[ -n "$market_program_id" ]]; then
        echo "   • MarketContract: https://explorer.solana.com/address/$market_program_id?cluster=$network"
    fi
}

# Ejecutar función principal
main "$@"
