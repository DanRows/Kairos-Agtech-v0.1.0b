# 🚀 Blockchain Tests Tools - Kairos

Herramientas completas para configuración, despliegue, testing y monitoreo de la integración blockchain de Kairos.

## 📁 Estructura de Herramientas

```
blockchain tests tools/
├── setup_blockchain_env.sh     # Configuración completa del entorno
├── deploy_contracts.sh         # Despliegue de contratos inteligentes
├── test_contracts.sh           # Suite completa de tests
├── monitor_contracts.sh        # Monitoreo en tiempo real
├── test_backend_integration.sh # Tests de integración backend
├── config/
│   └── test_config.json        # Configuración de testing
└── docs/
    └── README.md              # Documentación detallada
```

## 🚀 Inicio Rápido

### 1. Configuración del Entorno
```bash
# Configuración completa automática
./setup_blockchain_env.sh --full

# Solo instalar Solana CLI
./setup_blockchain_env.sh --solana-only

# Verificar instalación
./setup_blockchain_env.sh --verify
```

### 2. Despliegue de Contratos
```bash
# Desplegar en devnet
./deploy_contracts.sh --devnet

# Desplegar contratos específicos
./deploy_contracts.sh --devnet --trace-only

# Ver estado de despliegues
./deploy_contracts.sh --status
```

### 3. Testing Completo
```bash
# Tests completos
./test_contracts.sh --all --devnet

# Tests unitarios
./test_contracts.sh --unit

# Tests de integración
./test_backend_integration.sh --full
```

### 4. Monitoreo Continuo
```bash
# Monitoreo básico
./monitor_contracts.sh --start

# Solo alertas
./monitor_contracts.sh --alerts

# Estado actual
./monitor_contracts.sh --status --detailed
```

## 🛠️ Herramientas Detalladas

### 🔧 Configuración (`setup_blockchain_env.sh`)

**Funcionalidades:**
- Instalación automática de Rust, Solana CLI, Anchor
- Configuración de wallet de desarrollo
- Variables de entorno para blockchain
- Verificación completa de instalación

**Uso típico:**
```bash
# Primera vez - instalación completa
./setup_blockchain_env.sh --full

# Después de cambios - solo verificar
./setup_blockchain_env.sh --verify
```

### 🚀 Despliegue (`deploy_contracts.sh`)

**Funcionalidades:**
- Despliegue de TraceContract y MarketContract
- Verificación automática de despliegue
- Backup de configuraciones existentes
- Generación de reportes de despliegue

**Uso típico:**
```bash
# Despliegue completo en devnet
./deploy_contracts.sh --devnet

# Desplegar solo un contrato
./deploy_contracts.sh --devnet --trace-only

# Redeploy con limpieza
./deploy_contracts.sh --clean --devnet
```

### 🧪 Testing (`test_contracts.sh`)

**Funcionalidades:**
- Tests unitarios de contratos
- Tests de integración entre contratos
- Tests end-to-end con frontend
- Tests de estrés y carga
- Tests de seguridad básicos
- Generación de reportes de cobertura

**Uso típico:**
```bash
# Suite completa de tests
./test_contracts.sh --all --devnet

# Tests unitarios con output detallado
./test_contracts.sh --unit --verbose

# Tests de estrés
./test_contracts.sh --stress --local
```

### 🔗 Integración (`test_backend_integration.sh`)

**Funcionalidades:**
- Validación de endpoints blockchain del backend
- Tests de flujo completo de datos
- Medición de rendimiento y latencia
- Tests con datos simulados y reales

**Uso típico:**
```bash
# Tests completos (requiere backend corriendo)
./test_backend_integration.sh --full

# Tests con datos simulados
./test_backend_integration.sh --mock

# Solo tests de API
./test_backend_integration.sh --api-only
```

### 📊 Monitoreo (`monitor_contracts.sh`)

**Funcionalidades:**
- Monitoreo continuo del estado de contratos
- Alertas automáticas por problemas
- Métricas de rendimiento en tiempo real
- Reportes periódicos detallados
- Detección de anomalías

**Uso típico:**
```bash
# Monitoreo continuo básico
./monitor_contracts.sh --start

# Monitoreo con alertas cada 60 segundos
./monitor_contracts.sh --alerts --interval 60

# Estado actual detallado
./monitor_contracts.sh --status --detailed
```

## ⚙️ Configuración

### Archivo de Configuración (`config/test_config.json`)

```json
{
  "networks": {
    "devnet": {
      "rpc_url": "https://api.devnet.solana.com",
      "contracts": {
        "trace_contract": {
          "program_id": "Trace1111111111111111111111111111111111",
          "deployed": false
        }
      }
    }
  },
  "test_wallets": {
    "dev_wallet_1": "7xKXtg2CW87Qx5T6fL9KQDbHd1F1JnCzq7JRtqNuB7mj"
  },
  "performance_targets": {
    "transaction_confirmation": {
      "target_ms": 30000
    }
  }
}
```

## 📊 Métricas y Monitoreo

### Métricas Recopiladas
- **Estado de contratos**: Activo/inactivo
- **Balance de cuentas**: SOL disponible
- **Transacciones recientes**: Últimas 24h
- **Latencia de red**: Ping promedio
- **Uso de recursos**: Compute units
- **Tasa de éxito**: Transacciones exitosas vs fallidas

### Alertas Configurables
- Contrato caído (>5 minutos)
- Latencia alta (>10 segundos)
- Balance bajo (<0.1 SOL)
- Tasa de error elevada (>5%)

## 🔄 Flujos de Trabajo Recomendados

### 🚀 Desarrollo Inicial
```bash
# 1. Configurar entorno
./setup_blockchain_env.sh --full

# 2. Desplegar contratos
./deploy_contracts.sh --devnet

# 3. Ejecutar tests básicos
./test_contracts.sh --unit --devnet

# 4. Iniciar monitoreo
./monitor_contracts.sh --start
```

### 🔄 Desarrollo Iterativo
```bash
# 1. Verificar estado
./monitor_contracts.sh --status

# 2. Ejecutar tests
./test_contracts.sh --all --devnet

# 3. Tests de integración
./test_backend_integration.sh --full
```

### 🚨 Troubleshooting
```bash
# Verificar instalación
./setup_blockchain_env.sh --verify

# Ver logs de despliegue
cat deploy/logs/deploy_*.log

# Ver estado de contratos
./monitor_contracts.sh --status --detailed

# Limpiar y redeploy
./deploy_contracts.sh --clean --devnet
```

## 📁 Archivos Generados

```
blockchain tests tools/
├── deploy/
│   ├── logs/          # Logs de despliegue
│   ├── config/        # Configuraciones de contratos
│   └── *.log          # Logs específicos
├── test/
│   ├── logs/          # Logs de tests
│   ├── reports/       # Reportes de tests
│   └── metrics/       # Métricas de rendimiento
├── integration/
│   ├── logs/          # Logs de integración
│   ├── reports/       # Reportes de integración
│   └── metrics/       # Métricas de integración
└── monitor/
    ├── logs/          # Logs de monitoreo
    ├── alerts/        # Registro de alertas
    ├── metrics/       # Métricas históricas
    └── reports/       # Reportes periódicos
```

## 🎯 Mejores Prácticas

### 🔒 Seguridad
- Nunca usar mainnet para testing
- Mantener balances mínimos en wallets de test
- Limpiar datos sensibles de logs
- Usar variables de entorno para configuración

### ⚡ Performance
- Ejecutar tests en paralelo cuando sea posible
- Configurar timeouts apropiados
- Monitorear uso de recursos
- Optimizar frecuencia de monitoreo

### 📊 Monitoreo
- Configurar alertas críticas
- Revisar logs regularmente
- Mantener métricas históricas
- Generar reportes periódicos

## 🆘 Solución de Problemas

### Errores Comunes

**"Anchor no encontrado"**
```bash
./setup_blockchain_env.sh --anchor-only
```

**"Wallet sin balance"**
```bash
solana airdrop 2
```

**"Contrato no desplegado"**
```bash
./deploy_contracts.sh --devnet --trace-only
```

**"Tests fallando"**
```bash
./test_contracts.sh --unit --verbose
```

## 📞 Soporte

Para soporte técnico:
1. Revisar logs en las carpetas correspondientes
2. Verificar estado con `./monitor_contracts.sh --status`
3. Ejecutar verificación completa: `./setup_blockchain_env.sh --verify`
4. Consultar documentación en `docs/`

## 🎉 Próximos Pasos

Después de configurar estas herramientas:

1. **Ejecutar tests iniciales**: `./test_contracts.sh --all --devnet`
2. **Configurar monitoreo**: `./monitor_contracts.sh --start`
3. **Probar integración**: `./test_backend_integration.sh --full`
4. **Documentar procesos**: Actualizar runbooks según necesidad

---

**¡Estas herramientas hacen que el desarrollo y mantenimiento de blockchain sea eficiente y confiable!** 🚀✨
