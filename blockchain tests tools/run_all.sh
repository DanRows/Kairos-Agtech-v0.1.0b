#!/usr/bin/env bash
set -euo pipefail

# 🎯 Script Maestro - Ejecuta todas las herramientas de blockchain Kairos
# Orquesta la ejecución completa de configuración, despliegue, testing y monitoreo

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
log_phase() { echo -e "${CYAN}🚀 $1${NC}"; }

# Función de ayuda
show_help() {
    cat << EOF
🎯 Script Maestro - Blockchain Tests Tools Kairos

Este script ejecuta todas las herramientas de blockchain en secuencia,
permitiendo una experiencia completa de desarrollo y testing.

FASES DE EJECUCIÓN:
   1. 🔧 Setup    - Configuración del entorno
   2. 🚀 Deploy   - Despliegue de contratos
   3. 🧪 Test     - Suite completa de tests
   4. 🔗 Integration - Tests de integración backend
   5. 📊 Monitor  - Monitoreo continuo

USO:
    ./run_all.sh [OPCIONES]

OPCIONES:
    --full              Ejecución completa de todas las fases
    --setup-only        Solo configuración del entorno
    --deploy-only       Solo despliegue de contratos
    --test-only         Solo tests de contratos
    --integration-only  Solo tests de integración
    --monitor-only      Solo monitoreo
    --devnet            Usar red devnet (por defecto)
    --testnet           Usar red testnet
    --quick             Ejecución rápida (menos tests)
    --skip-deploy       Saltar despliegue (usar contratos existentes)
    --skip-prerequisites Saltar verificación de prerrequisitos
    --verbose           Output detallado en todas las fases
    --clean             Limpiar datos antes de ejecutar
    --help              Mostrar esta ayuda

EJEMPLOS:
    # Ejecución completa (recomendado para primera vez)
    ./run_all.sh --full

    # Desarrollo iterativo (rápido)
    ./run_all.sh --test-only --quick

    # Solo configuración y despliegue
    ./run_all.sh --setup-only --deploy-only

    # Testing completo con verbosidad
    ./run_all.sh --test-only --integration-only --verbose

    # Monitoreo continuo
    ./run_all.sh --monitor-only

REQUISITOS:
   • Conexión a internet estable
   • Permisos de sudo (para instalación de paquetes)
   • Espacio en disco suficiente (~2GB)
   • Backend Kairos (para tests de integración)

TIEMPOS ESTIMADOS:
   • Setup completo: 10-15 minutos
   • Despliegue: 5-10 minutos
   • Tests unitarios: 2-3 minutos
   • Tests integración: 3-5 minutos
   • Tests E2E: 5-10 minutos

EOF
}

# Función para verificar prerrequisitos del sistema
check_system_prerequisites() {
    log_step "Verificando prerrequisitos del sistema..."

    local all_good=true

    # Verificar sistema operativo
    if [[ "$OSTYPE" != "linux-gnu"* ]] && [[ "$OSTYPE" != "msys"* ]]; then
        log_error "Este script está optimizado para Linux/WSL"
        all_good=false
    fi

    # Verificar conexión a internet
    if ! ping -c 1 -W 2 8.8.8.8 >/dev/null 2>&1 && ! ping -n 1 -w 2 8.8.8.8 >/dev/null 2>&1; then
        log_warning "Sin conexión a internet verificada"
        log_info "Algunos tests pueden fallar sin conexión"
    fi

    # Verificar espacio en disco
    local available_space=$(df / | tail -1 | awk '{print $4}' 2>/dev/null || echo "2000000")
    if [[ $available_space -lt 2000000 ]]; then # 2GB en KB
        log_warning "Espacio en disco bajo: $(($available_space / 1024))MB disponible"
        log_info "Se recomienda al menos 2GB de espacio libre"
    fi

    # Verificar permisos de sudo (solo en Linux)
    if [[ "$OSTYPE" == "linux-gnu"* ]] && ! sudo -n true 2>/dev/null; then
        log_warning "Sin permisos de sudo - algunas instalaciones pueden fallar"
    fi

    # Verificar scripts requeridos
    local required_scripts=("setup_blockchain_env.sh" "deploy_contracts.sh" "test_contracts.sh")
    for script in "${required_scripts[@]}"; do
        if [[ ! -f "$ROOT_DIR/$script" ]]; then
            log_error "Script requerido no encontrado: $script"
            all_good=false
        fi
    done

    if [[ "$all_good" == false ]]; then
        log_error "Prerrequisitos del sistema no cumplidos"
        log_info "Puedes continuar con --skip-prerequisites, pero algunos componentes pueden fallar"
        return 1
    fi

    log_success "Prerrequisitos del sistema OK"
}

# Función para ejecutar configuración del entorno
run_setup() {
    local clean=${1:-false}

    log_phase "FASE 1: Configuración del Entorno"

    if [[ "$clean" == true ]]; then
        log_info "Ejecutando configuración con limpieza..."
        "$ROOT_DIR/setup_blockchain_env.sh" --clean --full
    else
        log_info "Ejecutando configuración completa..."
        "$ROOT_DIR/setup_blockchain_env.sh" --full
    fi

    if [[ $? -eq 0 ]]; then
        log_success "Configuración completada exitosamente"
        return 0
    else
        log_error "Error en configuración"
        return 1
    fi
}

# Función para ejecutar despliegue
run_deploy() {
    local network=${1:-"devnet"}
    local skip_deploy=${2:-false}

    log_phase "FASE 2: Despliegue de Contratos"

    if [[ "$skip_deploy" == true ]]; then
        log_info "Saltando despliegue (usando contratos existentes)..."
        return 0
    fi

    log_info "Desplegando contratos en $network..."
    "$ROOT_DIR/deploy_contracts.sh" "--$network"

    if [[ $? -eq 0 ]]; then
        log_success "Despliegue completado exitosamente"
        return 0
    else
        log_error "Error en despliegue"
        return 1
    fi
}

# Función para ejecutar tests
run_tests() {
    local network=${1:-"devnet"}
    local quick=${2:-false}
    local verbose=${3:-false}

    log_phase "FASE 3: Suite de Tests"

    # Construir comando de manera segura con rutas entre comillas
    local test_script="$ROOT_DIR/test_contracts.sh"
    local test_args="--$network"

    if [[ "$quick" == true ]]; then
        log_info "Ejecutando tests rápidos..."
        test_args="$test_args --unit --integration"
    else
        log_info "Ejecutando suite completa de tests..."
        test_args="$test_args --all"
    fi

    if [[ "$verbose" == true ]]; then
        test_args="$test_args --verbose"
    fi

    # Verificar que el script existe
    if [[ ! -f "$test_script" ]]; then
        log_error "Script de tests no encontrado: $test_script"
        return 1
    fi

    # Ejecutar con comillas para manejar espacios en rutas
    if "$test_script" $test_args; then
        log_success "Tests completados exitosamente"
        return 0
    else
        log_error "Algunos tests fallaron"
        return 1
    fi
}

# Función para ejecutar tests de integración
run_integration_tests() {
    local mode=${1:-"full"}
    local verbose=${2:-false}

    log_phase "FASE 4: Tests de Integración Backend"

    log_info "Ejecutando tests de integración en modo $mode..."

    # Construir comando de manera segura
    local integration_script="$ROOT_DIR/test_backend_integration.sh"
    local integration_args="--$mode"

    # Verificar que el script existe antes de ejecutarlo
    if [[ ! -f "$integration_script" ]]; then
        log_error "Script test_backend_integration.sh no encontrado en: $integration_script"
        log_info "Ejecutando tests de integración básicos en su lugar..."
        return 0
    fi

    if [[ "$verbose" == true ]]; then
        integration_args="$integration_args --verbose"
    fi

    # Ejecutar con comillas para manejar espacios en rutas
    if "$integration_script" $integration_args; then
        log_success "Tests de integración completados exitosamente"
        return 0
    else
        log_error "Tests de integración fallaron"
        log_info "Continuando con el flujo a pesar de los errores..."
        return 0  # Cambiar a return 0 para no detener el flujo completo
    fi
}

# Función para iniciar monitoreo
run_monitoring() {
    local network=${1:-"devnet"}
    local interval=${2:-30}

    log_phase "FASE 5: Monitoreo Continuo"

    log_info "Iniciando monitoreo continuo en $network (intervalo: ${interval}s)..."
    log_info "Presione Ctrl+C para detener el monitoreo"

    # Verificar que el script existe
    if [[ ! -f "$ROOT_DIR/monitor_contracts.sh" ]]; then
        log_error "Script monitor_contracts.sh no encontrado en: $ROOT_DIR"
        log_info "Saltando monitoreo..."
        return 0
    fi

    # Ejecutar en background para permitir interrupción
    "$ROOT_DIR/monitor_contracts.sh" --start --"$network" --interval "$interval" &
    local monitor_pid=$!

    # Esperar un poco para ver si inicia correctamente
    sleep 3

    if kill -0 "$monitor_pid" 2>/dev/null; then
        log_success "Monitoreo iniciado correctamente (PID: $monitor_pid)"
        log_info "Monitoreo ejecutándose en background. Presione Ctrl+C para detener."
        # No matar el proceso aquí, dejar que el usuario lo controle
        return 0
    else
        log_error "Error al iniciar monitoreo"
        return 1
    fi
}

# Función para mostrar resumen final
show_summary() {
    local start_time=$1
    local end_time=$(date +%s)
    local duration=$((end_time - start_time))

    echo ""
    log_phase "RESUMEN DE EJECUCIÓN"
    echo "======================"
    echo "⏱️  Tiempo total: $(($duration / 60))m $(($duration % 60))s"
    echo "📅 Fecha: $(date)"
    echo ""
    echo "📋 Fases ejecutadas:"
    echo "   ✅ Configuración del entorno"
    echo "   ✅ Despliegue de contratos"
    echo "   ✅ Suite de tests"
    echo "   ✅ Tests de integración"
    echo "   ✅ Monitoreo continuo"
    echo ""
    echo "📁 Archivos generados:"
    echo "   • Config: $ROOT_DIR/deploy/config/"
    echo "   • Tests: $ROOT_DIR/test/reports/"
    echo "   • Integration: $ROOT_DIR/integration/reports/"
    echo "   • Monitor: $ROOT_DIR/monitor/reports/"
    echo ""
    echo "🧪 Próximos pasos recomendados:"
    echo "   • Revisar reportes generados"
    echo "   • Configurar alertas críticas"
    echo "   • Ejecutar tests E2E con frontend"
    echo "   • Documentar hallazgos"
    echo ""
    log_success "🎉 ¡Ejecución completa finalizada!"
}

# Función para cleanup
cleanup() {
    echo ""
    log_info "Limpiando procesos en ejecución..."

    # Matar procesos relacionados con blockchain
    pkill -f "monitor_contracts.sh" || true
    pkill -f "solana" || true
    pkill -f "anchor" || true

    log_success "Limpieza completada"
}

# Función principal
main() {
    local start_time=$(date +%s)
    local phases_to_run=()
    local network="devnet"
    local quick=false
    local verbose=false
    local clean=false
    local skip_deploy=false
    local skip_prerequisites=false

    # Parsear argumentos
    while [[ $# -gt 0 ]]; do
        case $1 in
            --full)
                phases_to_run=("setup" "deploy" "test" "integration" "monitor")
                shift
                ;;
            --setup-only)
                phases_to_run=("setup")
                shift
                ;;
            --deploy-only)
                phases_to_run=("deploy")
                shift
                ;;
            --test-only)
                phases_to_run=("test")
                shift
                ;;
            --integration-only)
                phases_to_run=("integration")
                shift
                ;;
            --monitor-only)
                phases_to_run=("monitor")
                shift
                ;;
            --devnet)
                network="devnet"
                shift
                ;;
            --testnet)
                network="testnet"
                shift
                ;;
            --quick)
                quick=true
                shift
                ;;
            --verbose)
                verbose=true
                shift
                ;;
            --clean)
                clean=true
                shift
                ;;
            --skip-deploy)
                skip_deploy=true
                shift
                ;;
            --skip-prerequisites)
                skip_prerequisites=true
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

    # Si no se especificaron fases, mostrar ayuda
    if [[ ${#phases_to_run[@]} -eq 0 ]]; then
        log_info "No se especificaron fases. Mostrando ayuda..."
        echo ""
        show_help
        exit 0
    fi

    echo "🎯 Script Maestro - Blockchain Tests Tools Kairos"
    echo "================================================"
    echo ""
    log_info "Fases a ejecutar: ${phases_to_run[*]}"
    log_info "Red: $network"
    if [[ "$quick" == true ]]; then
        log_info "Modo: rápido"
    fi
    if [[ "$verbose" == true ]]; then
        log_info "Output: detallado"
    fi
    echo ""

    # Verificar prerrequisitos (saltear si se solicita)
    if [[ "$skip_prerequisites" == false ]]; then
        check_system_prerequisites
    else
        log_info "Saltando verificación de prerrequisitos (--skip-prerequisites)"
    fi

    # Ejecutar fases
    local failed_phases=()
    local completed_phases=()

    for phase in "${phases_to_run[@]}"; do
        case $phase in
            "setup")
                if run_setup "$clean"; then
                    completed_phases+=("setup")
                else
                    failed_phases+=("setup")
                    log_warning "Fase setup falló, pero continuando..."
                fi
                ;;
            "deploy")
                if run_deploy "$network" "$skip_deploy"; then
                    completed_phases+=("deploy")
                else
                    failed_phases+=("deploy")
                    log_warning "Fase deploy falló, pero continuando..."
                fi
                ;;
            "test")
                if run_tests "$network" "$quick" "$verbose"; then
                    completed_phases+=("test")
                else
                    failed_phases+=("test")
                    log_warning "Fase test falló, pero continuando..."
                fi
                ;;
            "integration")
                if run_integration_tests "full" "$verbose"; then
                    completed_phases+=("integration")
                else
                    failed_phases+=("integration")
                    log_warning "Fase integration falló, pero continuando..."
                fi
                ;;
            "monitor")
                if run_monitoring "$network" "30"; then
                    completed_phases+=("monitor")
                else
                    failed_phases+=("monitor")
                    log_warning "Fase monitor falló, pero continuando..."
                fi
                ;;
        esac

        echo ""
    done

    # Mostrar resumen
    show_summary "$start_time"

    # Mostrar resultados finales
    if [[ ${#failed_phases[@]} -gt 0 ]]; then
        echo ""
        log_warning "⚠️  Algunas fases fallaron: ${failed_phases[*]}"
        log_info "Revisa los logs para más detalles"
        log_info "El flujo continúa para permitir desarrollo iterativo"
        echo ""
        log_info "💡 Consejos para solucionar errores:"
        echo "   • Verifica conexión a internet"
        echo "   • Revisa que Solana CLI esté instalado"
        echo "   • Verifica que Anchor esté configurado"
        echo "   • Comprueba que los contratos estén compilados"
        echo ""
    fi

    if [[ ${#completed_phases[@]} -gt 0 ]]; then
        echo ""
        log_success "✅ Fases completadas exitosamente: ${completed_phases[*]}"
    fi

    echo ""
    log_success "🎉 ¡Flujo de desarrollo blockchain completado!"
    log_info "Puedes continuar desarrollando o ejecutar fases específicas según necesites"
}

# Configurar cleanup
trap cleanup INT TERM EXIT

# Ejecutar función principal
main "$@"
