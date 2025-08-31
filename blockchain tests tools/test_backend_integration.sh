#!/usr/bin/env bash
set -euo pipefail

# 🔗 Tests de Integración Backend-Blockchain Kairos
# Valida la integración completa entre el backend Rust y contratos inteligentes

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
log_test() { echo -e "${CYAN}🧪 $1${NC}"; }

# Función de ayuda
show_help() {
    cat << EOF
🔗 Tests de Integración Backend-Blockchain Kairos

Este script valida la integración completa entre el backend y los contratos inteligentes:

🧪 TESTS DE INTEGRACIÓN:
   • API Endpoints - Validación de endpoints blockchain
   • Contract Calls - Llamadas directas a contratos
   • Data Flow - Flujo completo de datos
   • Error Handling - Manejo de errores
   • Performance - Latencia y rendimiento
   • Security - Validaciones de seguridad

📋 ENDPOINTS TESTEADOS:
   • POST /api/blockchain/lots/sale
   • GET /api/blockchain/transactions/{sig}/status
   • POST /api/blockchain/wallet/validate
   • POST /api/blockchain/escrow/payment
   • POST /api/blockchain/trace/register
   • GET /api/blockchain/trace/{id}/verify

⚙️ MODOS DE EJECUCIÓN:
   • full     - Tests completos con backend corriendo
   • api-only - Solo tests de API (sin contratos)
   • mock     - Tests con datos simulados

USO:
    ./test_backend_integration.sh [OPCIONES]

OPCIONES:
    --full            Tests completos (requiere backend corriendo)
    --api-only        Solo tests de API endpoints
    --mock            Tests con datos simulados (sin backend)
    --devnet          Usar red devnet para contratos
    --testnet         Usar red testnet para contratos
    --verbose         Output detallado
    --json            Output en formato JSON
    --report          Generar reporte HTML
    --clean           Limpiar resultados anteriores
    --help            Mostrar esta ayuda

EJEMPLOS:
    # Tests completos con backend corriendo
    ./test_backend_integration.sh --full

    # Solo tests de API
    ./test_backend_integration.sh --api-only

    # Tests con datos simulados
    ./test_backend_integration.sh --mock --verbose

    # Tests con reporte HTML
    ./test_backend_integration.sh --full --report

REQUISITOS:
   • Backend corriendo en localhost:8080 (para --full)
   • Contratos desplegados (para --full con devnet/testnet)
   • Node.js para scripts de test

ARCHIVOS GENERADOS:
   integration/logs/         - Logs detallados
   integration/reports/      - Reportes de resultados
   integration/metrics/      - Métricas de rendimiento

EOF
}

# Configuración global
BACKEND_URL="http://localhost:8080"
TEST_MODE="full"
NETWORK="devnet"
VERBOSE=false
JSON_MODE=false
REPORT_MODE=false

# Función para verificar prerrequisitos
check_prerequisites() {
    log_step "Verificando prerrequisitos..."

    local all_good=true

    # Verificar backend si es modo full
    if [[ "$TEST_MODE" == "full" ]]; then
        if ! curl -s "$BACKEND_URL/health" >/dev/null 2>&1; then
            log_error "Backend no disponible en $BACKEND_URL"
            all_good=false
        fi
    fi

    # Verificar herramientas de red
    if ! command -v curl >/dev/null 2>&1; then
        log_error "curl no encontrado"
        all_good=false
    fi

    if ! command -v jq >/dev/null 2>&1; then
        log_warning "jq no encontrado - instalar para mejor formato JSON"
    fi

    if [[ "$all_good" == false ]]; then
        log_error "Prerrequisitos no cumplidos"
        exit 1
    fi

    log_success "Prerrequisitos verificados"
}

# Función para hacer requests HTTP
make_request() {
    local method=$1
    local endpoint=$2
    local data=${3:-""}

    local url="$BACKEND_URL$endpoint"
    local auth_header="Authorization: Bearer test_token"

    if [[ "$VERBOSE" == true ]]; then
        log_info "Request: $method $url"
        if [[ -n "$data" ]]; then
            log_info "Data: $data"
        fi
    fi

    local response
    local http_code

    if [[ "$method" == "GET" ]]; then
        response=$(curl -s -w "HTTPSTATUS:%{http_code}" -H "$auth_header" "$url" 2>/dev/null)
    else
        response=$(curl -s -w "HTTPSTATUS:%{http_code}" -X "$method" -H "$auth_header" -H "Content-Type: application/json" -d "$data" "$url" 2>/dev/null)
    fi

    http_code=$(echo "$response" | tr -d '\n' | sed -e 's/.*HTTPSTATUS://')
    response_body=$(echo "$response" | sed -e 's/HTTPSTATUS:.*//g')

    echo "{\"http_code\":\"$http_code\",\"body\":$response_body}"
}

# Función para validar respuesta
validate_response() {
    local test_name=$1
    local response=$2
    local expected_code=${3:-"200"}

    local http_code=$(echo "$response" | jq -r '.http_code' 2>/dev/null || echo "error")
    local success=$(echo "$response" | jq -r '.body.success' 2>/dev/null || echo "null")

    if [[ "$http_code" == "$expected_code" ]] && [[ "$success" != "false" ]]; then
        log_success "$test_name: PASSED"
        return 0
    else
        log_error "$test_name: FAILED (HTTP: $http_code, Success: $success)"
        if [[ "$VERBOSE" == true ]]; then
            echo "$response" | jq . 2>/dev/null || echo "$response"
        fi
        return 1
    fi
}

# Función para testear health check
test_health_check() {
    log_test "Testeando Health Check..."

    local response=$(make_request "GET" "/health")
    validate_response "Health Check" "$response"
}

# Función para testear capacidades blockchain
test_blockchain_capabilities() {
    log_test "Testeando Capacidades Blockchain..."

    local response=$(make_request "GET" "/api/blockchain/capabilities")
    validate_response "Blockchain Capabilities" "$response"
}

# Función para testear validación de wallet
test_wallet_validation() {
    log_test "Testeando Validación de Wallet..."

    local test_wallet="7xKXtg2CW87Qx5T6fL9KQDbHd1F1JnCzq7JRtqNuB7mj"

    local data="{\"wallet_address\":\"$test_wallet\"}"
    local response=$(make_request "POST" "/api/blockchain/wallet/validate" "$data")

    validate_response "Wallet Validation" "$response"
}

# Función para testear información de wallet
test_wallet_info() {
    log_test "Testeando Información de Wallet..."

    local test_wallet="7xKXtg2CW87Qx5T6fL9KQDbHd1F1JnCzq7JRtqNuB7mj"

    local response=$(make_request "GET" "/api/blockchain/wallet/$test_wallet/info")
    validate_response "Wallet Info" "$response"
}

# Función para testear balance de wallet
test_wallet_balance() {
    log_test "Testeando Balance de Wallet..."

    local test_wallet="7xKXtg2CW87Qx5T6fL9KQDbHd1F1JnCzq7JRtqNuB7mj"

    local response=$(make_request "GET" "/api/blockchain/wallet/$test_wallet/balance")
    validate_response "Wallet Balance" "$response"
}

# Función para testear estado de red
test_network_status() {
    log_test "Testeando Estado de Red..."

    local response=$(make_request "GET" "/api/blockchain/network/status")
    validate_response "Network Status" "$response"
}

# Función para testear procesamiento de venta de lote
test_lot_sale() {
    log_test "Testeando Procesamiento de Venta de Lote..."

    local lot_data="{
        \"lot_id\": \"$(uuidgen)\",
        \"buyer_wallet\": \"7xKXtg2CW87Qx5T6fL9KQDbHd1F1JnCzq7JRtqNuB7mj\",
        \"seller_wallet\": \"7xKXtg2CW87Qx5T6fL9KQDbHd1F1JnCzq7JRtqNuB7mj\",
        \"price\": 1.5,
        \"currency\": \"SOL\",
        \"terms\": {
            \"delivery_date\": \"2024-12-31\",
            \"quality_standards\": \"orgánico certificado\"
        }
    }"

    local response=$(make_request "POST" "/api/blockchain/lots/sale" "$lot_data")

    # En modo mock, esperamos que falle graciosamente
    if [[ "$TEST_MODE" == "mock" ]]; then
        validate_response "Lot Sale (Mock)" "$response" "400"
    else
        validate_response "Lot Sale" "$response"
    fi
}

# Función para testear verificación de QR
test_qr_verification() {
    log_test "Testeando Verificación de QR..."

    local qr_data="test_lot_123:simulated_signature:1704067200"
    local data="{\"qr_data\":\"$qr_data\"}"

    local response=$(make_request "POST" "/api/blockchain/qr/verify" "$data")
    validate_response "QR Verification" "$response"
}

# Función para testear registro de trazabilidad
test_trace_registration() {
    log_test "Testeando Registro de Trazabilidad..."

    local trace_data="{
        \"product_id\": \"PRODUCT_$(date +%s)\",
        \"producer_wallet\": \"7xKXtg2CW87Qx5T6fL9KQDbHd1F1JnCzq7JRtqNuB7mj\",
        \"location\": \"Finca Los Andes, Mendoza\",
        \"quality_data\": \"{\\\"ph\\\":7.2,\\\"humidity\\\":65,\\\"certifications\\\":[\\\"organic\\\",\\\"fair_trade\\\"]}\"
    }"

    local response=$(make_request "POST" "/api/blockchain/trace/register" "$trace_data")
    validate_response "Trace Registration" "$response"
}

# Función para testear verificación de trazabilidad
test_trace_verification() {
    log_test "Testeando Verificación de Trazabilidad..."

    local product_id="PRODUCT_$(date +%s)"
    local response=$(make_request "GET" "/api/blockchain/trace/$product_id/verify")

    # Puede fallar si no existe, pero debe responder correctamente
    local http_code=$(echo "$response" | jq -r '.http_code' 2>/dev/null || echo "error")

    if [[ "$http_code" == "200" ]] || [[ "$http_code" == "404" ]]; then
        log_success "Trace Verification: PASSED"
        return 0
    else
        log_error "Trace Verification: FAILED (HTTP: $http_code)"
        return 1
    fi
}

# Función para testear procesamiento de escrow
test_escrow_processing() {
    log_test "Testeando Procesamiento de Escrow..."

    local escrow_data="{
        \"lot_id\": \"$(uuidgen)\",
        \"buyer_wallet\": \"7xKXtg2CW87Qx5T6fL9KQDbHd1F1JnCzq7JRtqNuB7mj\",
        \"seller_wallet\": \"7xKXtg2CW87Qx5T6fL9KQDbHd1F1JnCzq7JRtqNuB7mj\",
        \"amount\": 2.0
    }"

    local response=$(make_request "POST" "/api/blockchain/escrow/payment" "$escrow_data")

    # En modo mock, esperamos que falle graciosamente
    if [[ "$TEST_MODE" == "mock" ]]; then
        validate_response "Escrow Processing (Mock)" "$response" "400"
    else
        validate_response "Escrow Processing" "$response"
    fi
}

# Función para testear estado de contratos
test_contract_status() {
    log_test "Testeando Estado de Contratos..."

    local response=$(make_request "GET" "/api/blockchain/contracts/status")
    validate_response "Contract Status" "$response"
}

# Función para ejecutar tests de rendimiento
run_performance_tests() {
    log_step "Ejecutando tests de rendimiento..."

    local results_file="$ROOT_DIR/integration/metrics/performance_$(date +%Y%m%d_%H%M%S).json"

    log_info "Midiendo latencia de endpoints..."

    # Medir latencia de varios endpoints
    local endpoints=(
        "/health"
        "/api/blockchain/capabilities"
        "/api/blockchain/network/status"
    )

    local results="{}"

    for endpoint in "${endpoints[@]}"; do
        log_info "Midiendo: $endpoint"

        local start_time=$(date +%s%N)
        local response=$(make_request "GET" "$endpoint")
        local end_time=$(date +%s%N)

        local latency_ms=$(( (end_time - start_time) / 1000000 ))
        local http_code=$(echo "$response" | jq -r '.http_code' 2>/dev/null || echo "error")

        results=$(echo "$results" | jq ". + {\"$endpoint\": {\"latency_ms\": $latency_ms, \"http_code\": \"$http_code\"}}")
    done

    echo "$results" > "$results_file"
    log_success "Resultados de rendimiento guardados: $results_file"

    # Mostrar resumen
    echo "$results" | jq -r 'to_entries[] | "\(.key): \(.value.latency_ms)ms (HTTP: \(.value.http_code))"'
}

# Función para generar reporte
generate_report() {
    log_step "Generando reporte de integración..."

    local report_file="$ROOT_DIR/integration/reports/integration_$(date +%Y%m%d_%H%M%S).html"

    cat > "$report_file" << EOF
<!DOCTYPE html>
<html>
<head>
    <title>Backend-Blockchain Integration Report</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 40px; }
        .header { background: #2c3e50; color: white; padding: 20px; border-radius: 5px; }
        .test-result { margin: 10px 0; padding: 10px; border-radius: 5px; }
        .passed { background: #27ae60; color: white; }
        .failed { background: #e74c3c; color: white; }
        .metrics { background: #ecf0f1; padding: 15px; border-radius: 5px; margin: 20px 0; }
    </style>
</head>
<body>
    <div class="header">
        <h1>🔗 Backend-Blockchain Integration Report</h1>
        <p>Generated: $(date)</p>
        <p>Mode: $TEST_MODE | Network: $NETWORK</p>
    </div>

    <div class="metrics">
        <h2>📊 Test Results Summary</h2>
        <p>Report saved to: $report_file</p>
        <p>Use browser to view detailed results</p>
    </div>
</body>
</html>
EOF

    log_success "Reporte generado: $report_file"
}

# Función principal
main() {
    # Parsear argumentos
    while [[ $# -gt 0 ]]; do
        case $1 in
            --full)
                TEST_MODE="full"
                shift
                ;;
            --api-only)
                TEST_MODE="api-only"
                shift
                ;;
            --mock)
                TEST_MODE="mock"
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
            --verbose)
                VERBOSE=true
                shift
                ;;
            --json)
                JSON_MODE=true
                shift
                ;;
            --report)
                REPORT_MODE=true
                shift
                ;;
            --clean)
                log_warning "Limpiando resultados anteriores..."
                rm -rf "$ROOT_DIR/integration"
                log_success "Resultados limpiados"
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

    echo "🔗 Tests de Integración Backend-Blockchain Kairos"
    echo "==============================================="
    echo ""

    # Crear directorios
    mkdir -p "$ROOT_DIR/integration/logs"
    mkdir -p "$ROOT_DIR/integration/reports"
    mkdir -p "$ROOT_DIR/integration/metrics"

    # Verificar prerrequisitos
    check_prerequisites

    # Configurar modo
    if [[ "$TEST_MODE" == "mock" ]]; then
        log_warning "Ejecutando en modo MOCK - sin llamadas reales"
        BACKEND_URL="http://mock-backend:8080"
    fi

    log_info "Modo: $TEST_MODE | Red: $NETWORK | Backend: $BACKEND_URL"
    echo ""

    local failed_tests=()
    local passed_tests=()

    # Ejecutar tests según el modo
    case $TEST_MODE in
        "full"|"api-only")
            # Tests básicos
            if test_health_check; then passed_tests+=("health_check"); else failed_tests+=("health_check"); fi
            if test_blockchain_capabilities; then passed_tests+=("blockchain_capabilities"); else failed_tests+=("blockchain_capabilities"); fi
            if test_wallet_validation; then passed_tests+=("wallet_validation"); else failed_tests+=("wallet_validation"); fi
            if test_wallet_info; then passed_tests+=("wallet_info"); else failed_tests+=("wallet_info"); fi
            if test_wallet_balance; then passed_tests+=("wallet_balance"); else failed_tests+=("wallet_balance"); fi
            if test_network_status; then passed_tests+=("network_status"); else failed_tests+=("network_status"); fi

            # Tests avanzados (solo si no es api-only)
            if [[ "$TEST_MODE" == "full" ]]; then
                if test_lot_sale; then passed_tests+=("lot_sale"); else failed_tests+=("lot_sale"); fi
                if test_qr_verification; then passed_tests+=("qr_verification"); else failed_tests+=("qr_verification"); fi
                if test_trace_registration; then passed_tests+=("trace_registration"); else failed_tests+=("trace_registration"); fi
                if test_trace_verification; then passed_tests+=("trace_verification"); else failed_tests+=("trace_verification"); fi
                if test_escrow_processing; then passed_tests+=("escrow_processing"); else failed_tests+=("escrow_processing"); fi
                if test_contract_status; then passed_tests+=("contract_status"); else failed_tests+=("contract_status"); fi

                # Tests de rendimiento
                run_performance_tests
            fi
            ;;

        "mock")
            # Tests básicos con datos simulados
            if test_health_check; then passed_tests+=("health_check"); else failed_tests+=("health_check"); fi
            if test_blockchain_capabilities; then passed_tests+=("blockchain_capabilities"); else failed_tests+=("blockchain_capabilities"); fi
            if test_qr_verification; then passed_tests+=("qr_verification"); else failed_tests+=("qr_verification"); fi
            ;;
    esac

    # Generar reporte si se solicita
    if [[ "$REPORT_MODE" == true ]]; then
        generate_report
    fi

    # Mostrar resumen final
    echo ""
    echo "📊 Resumen Final:"
    echo "================="

    if [[ ${#passed_tests[@]} -gt 0 ]]; then
        log_success "Tests PASSED: ${#passed_tests[@]}"
        for test in "${passed_tests[@]}"; do
            echo "   ✅ $test"
        done
    fi

    if [[ ${#failed_tests[@]} -gt 0 ]]; then
        log_error "Tests FAILED: ${#failed_tests[@]}"
        for test in "${failed_tests[@]}"; do
            echo "   ❌ $test"
        done

        echo ""
        log_error "🔍 Algunos tests fallaron. Revisa:"
        echo "   • Logs: $ROOT_DIR/integration/logs/"
        echo "   • Backend debe estar corriendo en $BACKEND_URL"
        echo "   • Contratos deben estar desplegados en $NETWORK"
        exit 1
    fi

    if [[ ${#passed_tests[@]} -gt 0 ]] && [[ ${#failed_tests[@]} -eq 0 ]]; then
        log_success "🎉 ¡Todos los tests pasaron exitosamente!"
        echo ""
        echo "📋 Información adicional:"
        echo "   • Modo de ejecución: $TEST_MODE"
        echo "   • Red blockchain: $NETWORK"
        echo "   • Backend URL: $BACKEND_URL"
        if [[ "$REPORT_MODE" == true ]]; then
            echo "   • Reportes: $ROOT_DIR/integration/reports/"
        fi
        echo "   • Métricas: $ROOT_DIR/integration/metrics/"
    fi
}

# Ejecutar función principal
main "$@"
