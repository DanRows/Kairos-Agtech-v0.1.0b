# 🏗️ Smart Contracts - Kairos Agricultural Blockchain

Este directorio contiene los contratos inteligentes de Solana que implementan la funcionalidad blockchain de Kairos.

## 📋 Contratos Implementados

### 1. TraceContract (`trace_contract/`)
**Propósito**: Trazabilidad inmutable de productos agrícolas

**Funcionalidades:**
- ✅ Registrar trazabilidad inicial de productos
- ✅ Agregar entradas al historial de trazabilidad
- ✅ Verificar trazabilidad de productos
- ✅ Obtener historial completo
- ✅ Desactivar trazabilidad

**Instrucciones principales:**
- `register_trace()` - Registrar nueva trazabilidad
- `add_trace_entry()` - Agregar entrada al historial
- `verify_trace()` - Verificar trazabilidad
- `get_trace_history()` - Obtener historial completo
- `deactivate_trace()` - Desactivar trazabilidad

### 2. MarketContract (`market_contract/`)
**Propósito**: Marketplace agrícola con sistema de escrow

**Funcionalidades:**
- ✅ Crear ofertas de venta
- ✅ Aceptar ofertas con escrow
- ✅ Liberar fondos después de entrega
- ✅ Resolver disputas
- ✅ Cancelar ofertas
- ✅ Depositar fondos en escrow

**Instrucciones principales:**
- `create_sale_offer()` - Crear oferta de venta
- `accept_offer()` - Aceptar oferta (deposita en escrow)
- `release_funds()` - Liberar fondos al vendedor
- `resolve_dispute()` - Resolver disputas
- `cancel_offer()` - Cancelar oferta
- `deposit_to_escrow()` - Depositar fondos manualmente

## 🚀 Despliegue y Desarrollo

### Configuración Inicial

```bash
# Ejecutar script de configuración
./blockchain/setup_anchor.sh

# O manualmente:
# 1. Instalar dependencias
sudo apt install build-essential
# 2. Instalar Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# 3. Instalar Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/v1.18.4/install)"
# 4. Instalar Anchor
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
avm install latest
avm use latest
```

### Construir Contratos

```bash
# Construir TraceContract
cd blockchain/contracts/trace_contract
anchor build

# Construir MarketContract
cd ../market_contract
anchor build
```

### Desplegar en Devnet

```bash
# Desplegar TraceContract
cd blockchain/contracts/trace_contract
anchor deploy

# Desplegar MarketContract
cd ../market_contract
anchor deploy
```

### Ejecutar Tests

```bash
# Tests de TraceContract
cd blockchain/contracts/trace_contract
anchor test

# Tests de MarketContract
cd ../market_contract
anchor test
```

## 🔧 Configuración

### Variables de Entorno

```bash
# .env
SOLANA_RPC_URL=https://api.devnet.solana.com
TRACE_CONTRACT_ID=Trace11111111111111111111111111111111111
MARKET_CONTRACT_ID=Market111111111111111111111111111111111111
SOLANA_FEE_PAYER_KEYPAIR=your_keypair_here
```

### IDs de Programa (Devnet)

- **TraceContract**: `Trace11111111111111111111111111111111111`
- **MarketContract**: `Market111111111111111111111111111111111111`

## 📊 Estructuras de Datos

### TraceAccount
```rust
pub struct TraceAccount {
    pub product_id: String,      // ID del producto
    pub producer: Pubkey,        // Productor original
    pub location: String,        // Ubicación actual
    pub quality_data: String,    // Datos de calidad
    pub timestamp: i64,          // Último timestamp
    pub is_active: bool,         // Estado activo
    pub created_at: i64,         // Fecha creación
    pub bump: u8,                // Bump para seeds
    pub history: Vec<TraceEntry>, // Historial
}
```

### SaleOffer
```rust
pub struct SaleOffer {
    pub lot_id: String,              // ID del lote
    pub seller: Pubkey,              // Vendedor
    pub buyer: Option<Pubkey>,       // Comprador
    pub price: u64,                  // Precio en lamports
    pub delivery_date: i64,          // Fecha entrega
    pub quality_terms: String,       // Términos calidad
    pub status: SaleStatus,          // Estado oferta
    pub escrow_account: Pubkey,      // Cuenta escrow
    pub created_at: i64,             // Fecha creación
    // ... otros campos
}
```

## 🔒 Seguridad

### Medidas Implementadas
- ✅ Validación de inputs en todas las instrucciones
- ✅ Autorización basada en seeds de PDA
- ✅ Verificación de estados antes de operaciones
- ✅ Límites en tamaños de strings y arrays
- ✅ Eventos detallados para auditoría

### Consideraciones de Seguridad
- Los contratos usan Program Derived Addresses (PDAs) para cuentas
- Todas las transferencias requieren autorización explícita
- El sistema de escrow previene fraudes en transacciones
- Los timestamps se obtienen de Clock::get() de Solana

## 📈 Eventos Emitidos

### TraceContract Events
- `TraceRegisteredEvent` - Nueva trazabilidad registrada
- `TraceEntryAddedEvent` - Entrada agregada al historial
- `TraceVerifiedEvent` - Trazabilidad verificada
- `TraceHistoryEvent` - Historial consultado
- `TraceDeactivatedEvent` - Trazabilidad desactivada

### MarketContract Events
- `SaleOfferCreatedEvent` - Oferta de venta creada
- `SaleOfferAcceptedEvent` - Oferta aceptada
- `FundsReleasedEvent` - Fondos liberados
- `DisputeResolvedEvent` - Disputa resuelta
- `SaleOfferCancelledEvent` - Oferta cancelada
- `EscrowDepositEvent` - Depósito en escrow

## 🧪 Testing

### Cobertura de Tests
- ✅ Tests unitarios para todas las instrucciones
- ✅ Tests de integración con frontend
- ✅ Tests E2E del flujo completo
- ✅ Tests de casos límite y errores
- ✅ Tests de seguridad y autorización

### Ejecutar Tests Completo
```bash
# Desde raíz del proyecto
npm run test:contracts

# O individualmente
cd blockchain/contracts/trace_contract && anchor test
cd blockchain/contracts/market_contract && anchor test
```

## 🚨 Manejo de Errores

### TraceContract Errors
- `InvalidProductId` - ID de producto inválido
- `ProductIdTooLong` - ID demasiado largo
- `InvalidLocation` - Ubicación inválida
- `TraceNotActive` - Trazabilidad no activa
- `UnauthorizedAccess` - Acceso no autorizado

### MarketContract Errors
- `InvalidLotId` - ID de lote inválido
- `InvalidPrice` - Precio inválido
- `OfferNotActive` - Oferta no activa
- `InsufficientFunds` - Fondos insuficientes
- `UnauthorizedSeller/Buyer` - Vendedor/comprador no autorizado

## 📞 Integración con Backend

Los contratos están diseñados para integrarse fácilmente con el backend de Kairos:

```rust
// Ejemplo de uso en backend/src/blockchain/client.rs
use trace_contract::cpi::accounts::RegisterTrace;
use market_contract::cpi::accounts::CreateSaleOffer;

// Integración completa con servicios existentes
impl BlockchainService {
    pub async fn register_trace_with_contract(&self, /* params */) -> Result<()>
    pub async fn create_sale_with_escrow(&self, /* params */) -> Result<()>
}
```

## 🎯 Próximos Pasos

1. **Despliegue en Mainnet**: Una vez probados en devnet
2. **Auditoría de Seguridad**: Contratar firma de auditoría
3. **Optimización de Gas**: Reducir costos de transacción
4. **Interfaz de Gobernanza**: Para actualizaciones del programa
5. **Integración con NFTs**: Para certificaciones agrícolas

---

**Estado**: ✅ Contratos implementados y listos para testing
**Próximo**: Integración completa con backend y frontend
