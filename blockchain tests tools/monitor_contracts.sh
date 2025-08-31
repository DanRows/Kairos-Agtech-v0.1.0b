#!/usr/bin/env bash
set -euo pipefail

# 📊 Monitor de Contratos Inteligentes Kairos
# Monitorea el estado, transacciones y rendimiento de contratos en tiempo real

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
log_monitor() { echo -e "${CYAN}📊 $1${NC}"; }

# Función de ayuda
show_help() {
    cat << EOF
📊 Monitor de Contratos Inteligentes Kairos

Este script monitorea el estado y rendimiento de los contratos inteligentes:

📈 MÉTRICAS MONITOREADAS:
   • Estado de contratos (activo/inactivo)
   • Balance de cuentas escrow
   • Transacciones recientes
   • Uso de recursos (CU/compute units)
   • Latencia de red
   • Errores y fallos

🎯 MODOS DE MONITOREO:
   • status     - Estado actual único
   • watch      - Monitoreo continuo
   • alerts     - Solo alertas de problemas
   • detailed   - Información detallada

🌐 REDES SOPORTADAS:
   • devnet     - Red de desarrollo
   • testnet    - Red de pruebas
   • mainnet    - Red principal

USO:
    ./monitor_contracts.sh [OPCIONES]

OPCIONES:
    --start         Iniciar monitoreo continuo
    --status        Mostrar estado actual
    --alerts        Monitoreo solo de alertas
    --detailed      Información muy detallada
    --devnet        Monitorear devnet (por defecto)
    --testnet       Monitorear testnet
    --mainnet       Monitorear mainnet
    --interval N    Intervalo en segundos (default: 30)
    --log-file FILE Archivo de log personalizado
    --quiet         Modo silencioso (solo alertas)
    --json          Output en formato JSON
    --clean         Limpiar datos de monitoreo
    --help          Mostrar esta ayuda

EJEMPLOS:
    # Monitoreo continuo básico
    ./monitor_contracts.sh --start

    # Estado actual detallado
    ./monitor_contracts.sh --status --detailed

    # Solo alertas cada 60 segundos
    ./monitor_contracts.sh --alerts --interval 60

    # Monitoreo silencioso con output JSON
    ./monitor_contracts.sh --start --quiet --json

    # Monitoreo de mainnet con logs personalizados
    ./monitor_contracts.sh --mainnet --log-file /var/log/kairos_monitor.log

REQUISITOS:
   • Solana CLI instalado y configurado
   • Contratos desplegados en la red objetivo
   • Conexión a internet estable

ARCHIVOS GENERADOS:
   monitor/logs/          - Logs de monitoreo
   monitor/metrics/       - Métricas históricas
   monitor/alerts/        - Registro de alertas
   monitor/reports/       - Reportes periódicos

EOF
}

# Configuración global
MONITOR_INTERVAL=30
NETWORK="devnet"
LOG_FILE=""
QUIET_MODE=false
JSON_MODE=false
ALERTS_ONLY=false
DETAILED_MODE=false

# Función para configurar red
setup_network() {
    log_step "Configurando red: $NETWORK"

    case $NETWORK in
        "devnet")
            solana config set --url https://api.devnet.solana.com >/dev/null 2>&1
            ;;
        "testnet")
            solana config set --url https://api.testnet.solana.com >/dev/null 2>&1
            ;;
        "mainnet")
            solana config set --url https://api.mainnet.solana.com >/dev/null 2>&1
            ;;
    esac

    log_success "Red configurada: $NETWORK"
}

# Función para crear directorios
setup_directories() {
    mkdir -p "$ROOT_DIR/monitor/logs"
    mkdir -p "$ROOT_DIR/monitor/metrics"
    mkdir -p "$ROOT_DIR/monitor/alerts"
    mkdir -p "$ROOT_DIR/monitor/reports"

    # Configurar log file por defecto
    if [[ -z "$LOG_FILE" ]]; then
        LOG_FILE="$ROOT_DIR/monitor/logs/monitor_$(date +%Y%m%d).log"
    fi
}

# Función para obtener información de contrato
get_contract_info() {
    local contract_name=$1
    local program_id=$2

    # Verificar si el programa existe
    if solana program show "$program_id" >/dev/null 2>&1; then
        local program_info=$(solana program show "$program_id" 2>/dev/null)
        local balance=$(solana balance "$program_id" 2>/dev/null || echo "0 SOL")
        local executable=$(echo "$program_info" | grep -o "Executable: [a-zA-Z]*" | cut -d' ' -f2 || echo "unknown")

        echo "{\"name\":\"$contract_name\",\"program_id\":\"$program_id\",\"status\":\"active\",\"balance\":\"$balance\",\"executable\":\"$executable\"}"
    else
        echo "{\"name\":\"$contract_name\",\"program_id\":\"$program_id\",\"status\":\"inactive\",\"balance\":\"0 SOL\",\"executable\":\"unknown\"}"
    fi
}

# Función para obtener métricas de red
get_network_metrics() {
    local slot=$(solana get-slot 2>/dev/null || echo "unknown")
    local block_height=$(solana get-block-height 2>/dev/null || echo "unknown")
    local ping_time=$(timeout 5 solana ping 2>&1 | grep -o "[0-9]*ms" | head -1 || echo "timeout")

    echo "{\"slot\":\"$slot\",\"block_height\":\"$block_height\",\"ping\":\"$ping_time\"}"
}

# Función para obtener transacciones recientes
get_recent_transactions() {
    local program_id=$1
    local limit=${2:-5}

    # Obtener transacciones recientes del programa
    local tx_list=$(solana transaction-history "$program_id" --limit "$limit" 2>/dev/null || echo "[]")

    echo "$tx_list" | jq -c . 2>/dev/null || echo "[]"
}

# Función para verificar alertas
check_alerts() {
    local contract_info=$1
    local alerts=()

    # Verificar estado del contrato
    local status=$(echo "$contract_info" | jq -r '.status' 2>/dev/null || echo "unknown")
    if [[ "$status" != "active" ]]; then
        alerts+=("Contract inactive: $(echo "$contract_info" | jq -r '.name' 2>/dev/null)")
    fi

    # Verificar balance bajo
    local balance=$(echo "$contract_info" | jq -r '.balance' 2>/dev/null || echo "0 SOL")
    if [[ "$balance" == "0 SOL" ]]; then
        alerts+=("Zero balance: $(echo "$contract_info" | jq -r '.name' 2>/dev/null)")
    fi

    # Verificar latencia alta
    local ping=$(get_network_metrics | jq -r '.ping' 2>/dev/null || echo "unknown")
    if [[ "$ping" == "timeout" ]]; then
        alerts+=("Network timeout detected")
    fi

    echo "${alerts[@]}"
}

# Función para generar reporte detallado
generate_detailed_report() {
    local timestamp=$(date -Iseconds)
    local report_file="$ROOT_DIR/monitor/reports/detailed_$(date +%Y%m%d_%H%M%S).json"

    log_monitor "Generando reporte detallado..."

    # Obtener información de contratos
    local trace_info=$(get_contract_info "TraceContract" "Trace1111111111111111111111111111111111")
    local market_info=$(get_contract_info "MarketContract" "Market111111111111111111111111111111111")

    # Obtener métricas de red
    local network_metrics=$(get_network_metrics)

    # Obtener transacciones recientes
    local trace_txs=$(get_recent_transactions "Trace1111111111111111111111111111111111" 3)
    local market_txs=$(get_recent_transactions "Market111111111111111111111111111111111" 3)

    # Crear reporte JSON
    cat > "$report_file" << EOF
{
    "timestamp": "$timestamp",
    "network": "$NETWORK",
    "contracts": {
        "trace_contract": $trace_info,
        "market_contract": $market_info
    },
    "network_metrics": $network_metrics,
    "recent_transactions": {
        "trace_contract": $trace_txs,
        "market_contract": $market_txs
    },
    "system_info": {
        "solana_version": "$(solana --version 2>/dev/null || echo 'unknown')",
        "wallet_address": "$(solana address 2>/dev/null || echo 'unknown')",
        "monitor_version": "1.0.0"
    }
}
EOF

    log_success "Reporte generado: $report_file"
}

# Función para mostrar estado actual
show_current_status() {
    local detailed=${1:-false}

    echo ""
    log_monitor "Estado Actual - $(date)"
    echo "========================"

    # Información de contratos
    echo ""
    echo "📋 Contratos:"
    local trace_info=$(get_contract_info "TraceContract" "Trace1111111111111111111111111111111111")
    local market_info=$(get_contract_info "MarketContract" "Market111111111111111111111111111111111")

    if [[ "$JSON_MODE" == true ]]; then
        echo "$trace_info"
        echo "$market_info"
    else
        echo "  • TraceContract: $(echo "$trace_info" | jq -r '.status') - $(echo "$trace_info" | jq -r '.balance')"
        echo "  • MarketContract: $(echo "$market_info" | jq -r '.status') - $(echo "$market_info" | jq -r '.balance')"
    fi

    # Métricas de red
    if [[ "$detailed" == true ]]; then
        echo ""
        echo "🌐 Red:"
        local network_metrics=$(get_network_metrics)

        if [[ "$JSON_MODE" == true ]]; then
            echo "$network_metrics"
        else
            echo "  • Slot: $(echo "$network_metrics" | jq -r '.slot')"
            echo "  • Block Height: $(echo "$network_metrics" | jq -r '.block_height')"
            echo "  • Ping: $(echo "$network_metrics" | jq -r '.ping')"
        fi
    fi

    # Verificar alertas
    local trace_alerts=($(check_alerts "$trace_info"))
    local market_alerts=($(check_alerts "$market_info"))

    if [[ ${#trace_alerts[@]} -gt 0 ]] || [[ ${#market_alerts[@]} -gt 0 ]]; then
        echo ""
        echo "🚨 Alertas:"
        for alert in "${trace_alerts[@]}"; do
            log_warning "TraceContract: $alert"
        done
        for alert in "${market_alerts[@]}"; do
            log_warning "MarketContract: $alert"
        done
    fi

    echo ""
}

# Función de monitoreo continuo
start_continuous_monitoring() {
    log_monitor "Iniciando monitoreo continuo (intervalo: ${MONITOR_INTERVAL}s)"
    log_info "Presiona Ctrl+C para detener"

    # Archivo para métricas históricas
    local metrics_file="$ROOT_DIR/monitor/metrics/$(date +%Y%m%d_%H%M%S).csv"

    # Crear header del CSV
    echo "timestamp,trace_status,trace_balance,market_status,market_balance,slot,block_height,ping" > "$metrics_file"

    while true; do
        # Obtener datos
        local trace_info=$(get_contract_info "TraceContract" "Trace1111111111111111111111111111111111")
        local market_info=$(get_contract_info "MarketContract" "Market111111111111111111111111111111111")
        local network_metrics=$(get_network_metrics)

        # Extraer valores
        local trace_status=$(echo "$trace_info" | jq -r '.status')
        local trace_balance=$(echo "$trace_info" | jq -r '.balance')
        local market_status=$(echo "$market_info" | jq -r '.status')
        local market_balance=$(echo "$market_info" | jq -r '.balance')
        local slot=$(echo "$network_metrics" | jq -r '.slot')
        local block_height=$(echo "$network_metrics" | jq -r '.block_height')
        local ping=$(echo "$network_metrics" | jq -r '.ping')

        # Guardar en CSV
        echo "$(date -Iseconds),$trace_status,$trace_balance,$market_status,$market_balance,$slot,$block_height,$ping" >> "$metrics_file"

        # Mostrar información si no está en modo quiet
        if [[ "$QUIET_MODE" == false ]]; then
            if [[ "$JSON_MODE" == true ]]; then
                # Output JSON
                cat << EOF
{
    "timestamp": "$(date -Iseconds)",
    "contracts": {
        "trace": $trace_info,
        "market": $market_info
    },
    "network": $network_metrics
}
EOF
            else
                # Output legible
                echo "$(date +%H:%M:%S) | Trace: $trace_status ($trace_balance) | Market: $market_status ($market_balance) | Slot: $slot | Ping: $ping"
            fi
        fi

        # Verificar alertas
        local trace_alerts=($(check_alerts "$trace_info"))
        local market_alerts=($(check_alerts "$market_info"))

        if [[ ${#trace_alerts[@]} -gt 0 ]] || [[ ${#market_alerts[@]} -gt 0 ]]; then
            local alert_file="$ROOT_DIR/monitor/alerts/alert_$(date +%Y%m%d_%H%M%S).log"

            {
                echo "Timestamp: $(date -Iseconds)"
                echo "Network: $NETWORK"
                echo ""

                if [[ ${#trace_alerts[@]} -gt 0 ]]; then
                    echo "TraceContract Alerts:"
                    for alert in "${trace_alerts[@]}"; do
                        echo "  - $alert"
                    done
                    echo ""
                fi

                if [[ ${#market_alerts[@]} -gt 0 ]]; then
                    echo "MarketContract Alerts:"
                    for alert in "${market_alerts[@]}"; do
                        echo "  - $alert"
                    done
                    echo ""
                fi

                echo "Contract Status:"
                echo "$trace_info" | jq .
                echo "$market_info" | jq .
            } > "$alert_file"

            if [[ "$QUIET_MODE" == false ]]; then
                log_warning "🚨 Alertas detectadas - Log: $alert_file"
            fi
        fi

        # Generar reporte detallado cada hora
        if [[ $(date +%M) == "00" ]] && [[ $(date +%S) -lt 30 ]]; then
            generate_detailed_report
        fi

        # Esperar intervalo
        sleep "$MONITOR_INTERVAL"
    done
}

# Función principal
main() {
    # Parsear argumentos
    while [[ $# -gt 0 ]]; do
        case $1 in
            --start)
                CONTINUOUS_MODE=true
                shift
                ;;
            --status)
                STATUS_MODE=true
                shift
                ;;
            --alerts)
                ALERTS_ONLY=true
                shift
                ;;
            --detailed)
                DETAILED_MODE=true
                shift
                ;;
            --devnet)
                NETWORK="devnet"
                shift
                ;;
            --testnet)
                NETWORK="testnet"
                shift
                ;;
            --mainnet)
                NETWORK="mainnet"
                shift
                ;;
            --interval)
                MONITOR_INTERVAL="$2"
                shift 2
                ;;
            --log-file)
                LOG_FILE="$2"
                shift 2
                ;;
            --quiet)
                QUIET_MODE=true
                shift
                ;;
            --json)
                JSON_MODE=true
                shift
                ;;
            --clean)
                log_warning "Limpiando datos de monitoreo..."
                rm -rf "$ROOT_DIR/monitor"
                log_success "Datos limpiados"
                exit 0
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

    echo "📊 Monitor de Contratos Inteligentes Kairos"
    echo "=========================================="
    echo ""

    # Configurar red y directorios
    setup_network
    setup_directories

    # Ejecutar modo correspondiente
    if [[ "${STATUS_MODE:-false}" == true ]]; then
        show_current_status "$DETAILED_MODE"
    elif [[ "${CONTINUOUS_MODE:-false}" == true ]]; then
        # Configurar logging
        if [[ -n "$LOG_FILE" ]]; then
            exec > >(tee -a "$LOG_FILE") 2>&1
        fi

        start_continuous_monitoring
    else
        # Por defecto mostrar status
        show_current_status false
    fi
}

# Configurar trap para cleanup
cleanup() {
    echo ""
    log_info "Deteniendo monitoreo..."
    exit 0
}

trap cleanup INT TERM

# Ejecutar función principal
main "$@"
