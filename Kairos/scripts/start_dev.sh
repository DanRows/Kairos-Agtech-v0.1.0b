#!/usr/bin/env bash
set -euo pipefail

# 🚀 Desarrollo Kairos con Dioxus 0.7.0 - Hot Patching + Hot Reloading
# Optimizado para máxima velocidad y experiencia de desarrollo

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR/.."

# Cargar .env de forma robusta (workspace, raíz del repo, backend)
WORKSPACE_DIR="$(pwd)"
ENV_FILE=""
for candidate in "$WORKSPACE_DIR/.env" "$(dirname "$WORKSPACE_DIR")/.env" "$WORKSPACE_DIR/backend/.env"; do
  if [[ -f "$candidate" ]]; then
    ENV_FILE="$candidate"
    break
  fi
done
if [[ -n "${ENV_FILE:-}" ]]; then
  set -a
  source "$ENV_FILE"
  set +a
  echo "📄 .env cargado: $ENV_FILE"
else
  echo "ℹ️ .env no encontrado; usando variables por defecto"
fi

# Preparar caches en FS nativo de WSL para máxima velocidad
TARGET_BASE="${KAIROS_TARGET_BASE:-$HOME/.cache/kairos}"
mkdir -p "$TARGET_BASE"
export CARGO_TARGET_DIR="$TARGET_BASE/target"
export CARGO_INCREMENTAL=1

# Desactivar sccache temporalmente para evitar conflictos
# if command -v sccache >/dev/null 2>&1; then
#   export RUSTC_WRAPPER="sccache"
#   echo "⚡ sccache activado - Compilación ultra rápida"
# else
#   echo "ℹ️ sccache no disponible - Instalar con: cargo install sccache"
# fi
echo "ℹ️ sccache desactivado temporalmente para evitar conflictos"

# Verificar herramientas esenciales
command -v cargo >/dev/null 2>&1 || { echo "❌ cargo no encontrado"; exit 1; }
command -v dx >/dev/null 2>&1 || { echo "❌ dioxus-cli (dx) no encontrado. Instalar con: cargo install dioxus-cli"; exit 1; }

# Verificar herramientas blockchain (opcional)
BLOCKCHAIN_ENABLED="${BLOCKCHAIN_ENABLED:-false}"
if [[ "$BLOCKCHAIN_ENABLED" == "true" ]]; then
    echo "🔗 Modo blockchain activado"
    command -v solana >/dev/null 2>&1 || { echo "⚠️ Solana CLI no encontrado. Blockchain limitado."; }
    command -v anchor >/dev/null 2>&1 || { echo "⚠️ Anchor no encontrado. Despliegue limitado."; }
else
    echo "ℹ️ Modo desarrollo estándar (sin blockchain)"
fi

echo "🚀 Iniciando desarrollo Kairos con Dioxus 0.7.0"
echo "🔥 Hot Patching + Hot Reloading activado"
echo "⚡ Compilación incremental y cache optimizado"
echo ""

# Configuración de puertos
BACKEND_PORT="${SERVER_PORT:-8080}"
FRONTEND_PORT="${FRONTEND_PORT:-8082}"
DATABASE_URL="${DATABASE_URL:-postgres://localhost/kairos}"

# Verificar si los puertos están disponibles
check_port() {
  local port=$1
  local service=$2
  if lsof -i :$port >/dev/null 2>&1; then
    echo "❌ Puerto $port ya está en uso por otro servicio"
    echo "   Detener el servicio o cambiar el puerto en .env"
    exit 1
  fi
}

echo "🔍 Verificando puertos disponibles..."
check_port $BACKEND_PORT "Backend"
check_port $FRONTEND_PORT "Frontend"
echo "✅ Puertos disponibles"

echo "🔧 Configuración:"
echo "   Backend:  http://localhost:$BACKEND_PORT"
echo "   Frontend: http://localhost:$FRONTEND_PORT"
echo "   Database: $DATABASE_URL"
echo ""

# Backend hot reload con cargo-watch optimizado
echo "🔧 Iniciando backend con hot reload..."
if command -v cargo-watch >/dev/null 2>&1; then
  ( cd backend && 
    RUST_LOG=info,actix_web=debug \
    RUST_BACKTRACE=1 \
    cargo watch -q -c -w src -w Cargo.toml \
    -x "run --package kairos-backend" \
  ) &
  BACK_PID=$!
  echo "   ✅ Backend iniciado (PID: $BACK_PID) - Hot reload activo"
else
  echo "   ⚠️  cargo-watch no disponible - Instalar con: cargo install cargo-watch"
  ( cd backend && 
    RUST_LOG=info,actix_web=debug \
    RUST_BACKTRACE=1 \
    cargo run --package kairos-backend \
  ) &
  BACK_PID=$!
  echo "   ✅ Backend iniciado (PID: $BACK_PID) - Reinicio manual requerido"
fi

# Esperar un momento para que el backend se inicie
sleep 5

# Frontend hot reload con Dioxus 0.7.0 optimizado
echo "🌐 Iniciando frontend con Dioxus 0.7.0..."
echo "   🚀 Hot Patching + Hot Reloading activado"
echo "   ⚡ Compilación WASM optimizada"
echo "   🔥 Cambios instantáneos sin recarga completa"

( cd frontend && 
  # Comando optimizado para Dioxus 0.7.0
  dx serve \
    --platform web \
    --hot-reload true \
    --port "$FRONTEND_PORT" \
) &
FRONT_PID=$!

echo "   ✅ Frontend iniciado (PID: $FRONT_PID)"
echo ""

# Esperar un momento para que los servicios se inicien
sleep 3

# Función para iniciar servicios blockchain (opcional)
start_blockchain_services() {
    if [[ "$BLOCKCHAIN_ENABLED" != "true" ]]; then
        return 0
    fi

    echo "🔗 Iniciando servicios blockchain..."

    # Verificar que estamos en el directorio correcto para blockchain
    if [[ -d "../blockchain tests tools" ]]; then
        cd "../blockchain tests tools"

        # Iniciar monitoreo blockchain en background
        if command -v solana >/dev/null 2>&1; then
            echo "   📊 Iniciando monitoreo blockchain..."
            ./monitor_contracts.sh --start --devnet --interval 30 &
            MONITOR_PID=$!
            echo "   ✅ Monitor blockchain: Activo (PID: $MONITOR_PID)"
        fi

        # Regresar al directorio del proyecto
        cd "../Kairos"
    fi
}

# Verificar estado de los servicios
echo "🔍 Verificando estado de servicios..."
if kill -0 "$BACK_PID" 2>/dev/null; then
  echo "   ✅ Backend: Activo (PID: $BACK_PID)"
else
  echo "   ❌ Backend: Falló al iniciar"
fi

if kill -0 "$FRONT_PID" 2>/dev/null; then
  echo "   ✅ Frontend: Activo (PID: $FRONT_PID)"
else
  echo "   ❌ Frontend: Falló al iniciar"
fi

# Iniciar servicios blockchain si está habilitado
start_blockchain_services

echo ""
echo "🎯 Desarrollo Kairos iniciado exitosamente!"
echo ""
echo "📱 URLs de acceso:"
echo "   🔧 Backend API:  http://localhost:$BACKEND_PORT"
echo "   🌐 Frontend App: http://localhost:$FRONTEND_PORT"
echo "   📊 Health Check: http://localhost:$BACKEND_PORT/health"

if [[ "$BLOCKCHAIN_ENABLED" == "true" ]]; then
    echo "   🔗 Solana Explorer: https://explorer.solana.com/?cluster=devnet"
    echo "   👛 Wallet: $(solana address 2>/dev/null || echo 'N/A')"
fi

echo ""
echo "🧪 Para pruebas E2E:"
echo "   Terminal 1: ./scripts/e2e_testing.sh --start"
echo "   Terminal 2: ./scripts/e2e_testing.sh --test"
echo "   O ejecutar todo: ./scripts/e2e_testing.sh --full"

if [[ "$BLOCKCHAIN_ENABLED" == "true" ]]; then
    echo ""
    echo "🔗 Para desarrollo blockchain:"
    echo "   Terminal 3: cd ../'blockchain tests tools' && ./run_all.sh --test-only"
    echo "   Desplegar contratos: cd ../'blockchain tests tools' && ./run_all.sh --deploy-only"
fi

echo ""
echo "🔧 Comandos útiles:"
echo "   Ver logs backend:  tail -f backend/target/debug/kairos-backend.log"
echo "   Ver logs frontend: tail -f frontend/target/debug/dioxus.log"
echo "   Reiniciar backend: kill -HUP $BACK_PID"
echo "   Reiniciar frontend: kill -HUP $FRONT_PID"

if [[ "$BLOCKCHAIN_ENABLED" == "true" ]] && [[ -n "${MONITOR_PID:-}" ]]; then
    echo "   Ver logs blockchain: tail -f ../'blockchain tests tools'/monitor/logs/monitor.log"
    echo "   Reiniciar blockchain: kill -HUP $MONITOR_PID"
fi

echo ""
echo "💡 Tips Dioxus 0.7.0:"
echo "   - Hot Patching: Cambios instantáneos en componentes"
echo "   - Hot Reloading: Recarga automática en cambios"
echo "   - Dev Mode: Logs detallados y debugging avanzado"

if [[ "$BLOCKCHAIN_ENABLED" == "true" ]]; then
    echo ""
    echo "🔗 Tips Blockchain:"
    echo "   - Wallet configurada para devnet"
    echo "   - Monitoreo automático de contratos"
    echo "   - Balance actual: $(solana balance 2>/dev/null || echo 'Verificar wallet')"
    echo ""
    echo "🔧 Para habilitar blockchain permanentemente:"
    echo "   Agregar en .env: BLOCKCHAIN_ENABLED=true"
fi
echo ""

# Función de limpieza mejorada
cleanup() {
  echo ""
  echo "🛑 Deteniendo servicios Kairos..."

  # Detener backend
  if kill -0 "$BACK_PID" 2>/dev/null; then
    echo "   🔧 Deteniendo backend (PID: $BACK_PID)..."
    kill "$BACK_PID" 2>/dev/null || true
    wait "$BACK_PID" 2>/dev/null || true
  fi

  # Detener frontend
  if kill -0 "$FRONT_PID" 2>/dev/null; then
    echo "   🌐 Deteniendo frontend (PID: $FRONT_PID)..."
    kill "$FRONT_PID" 2>/dev/null || true
    wait "$FRONT_PID" 2>/dev/null || true
  fi

  # Detener servicios blockchain
  if [[ -n "${MONITOR_PID:-}" ]] && kill -0 "$MONITOR_PID" 2>/dev/null; then
    echo "   🔗 Deteniendo monitor blockchain (PID: $MONITOR_PID)..."
    kill "$MONITOR_PID" 2>/dev/null || true
    wait "$MONITOR_PID" 2>/dev/null || true
    # También detener procesos relacionados con blockchain
    pkill -f "monitor_contracts.sh" 2>/dev/null || true
  fi

  echo "✅ Servicios detenidos"
  echo "👋 ¡Hasta luego!"
  exit 0
}

# Configurar traps para limpieza
trap cleanup INT TERM EXIT

# Mantener el script ejecutándose y monitorear servicios
echo "🔄 Monitoreando servicios... (Ctrl+C para detener)"
echo ""

while true; do
  # Verificar que ambos servicios estén activos
  if ! kill -0 "$BACK_PID" 2>/dev/null; then
    echo "❌ Backend se detuvo inesperadamente"
    break
  fi

  if ! kill -0 "$FRONT_PID" 2>/dev/null; then
    echo "❌ Frontend se detuvo inesperadamente"
    break
  fi

  # Verificar servicios blockchain si están habilitados
  if [[ "$BLOCKCHAIN_ENABLED" == "true" ]] && [[ -n "${MONITOR_PID:-}" ]]; then
    if ! kill -0 "$MONITOR_PID" 2>/dev/null; then
      echo "⚠️ Monitor blockchain se detuvo inesperadamente"
      # Reiniciar automáticamente si es posible
      if [[ -f "../blockchain tests tools/monitor_contracts.sh" ]]; then
        echo "🔄 Reiniciando monitor blockchain..."
        cd "../blockchain tests tools"
        ./monitor_contracts.sh --start --devnet --interval 30 &
        MONITOR_PID=$!
        cd "../Kairos"
        echo "✅ Monitor blockchain reiniciado (PID: $MONITOR_PID)"
      fi
    fi
  fi

  # Mostrar estado cada 30 segundos
  sleep 30
  status_msg="🔄 Servicios activos - Backend: $BACK_PID, Frontend: $FRONT_PID"
  if [[ "$BLOCKCHAIN_ENABLED" == "true" ]] && [[ -n "${MONITOR_PID:-}" ]]; then
    status_msg="$status_msg, Blockchain: $MONITOR_PID"
  fi
  echo "$status_msg"
done

echo "❌ Uno o más servicios se detuvieron"
cleanup


