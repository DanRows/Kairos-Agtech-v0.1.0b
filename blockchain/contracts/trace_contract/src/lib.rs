use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};
use anchor_spl::metadata::{
    self,
    CreateMetadataAccountsV3,
    Metadata,
    UpdateMetadataAccountV2,
};

declare_id!("Trace1111111111111111111111111111111111");

/// Programa de trazabilidad para productos agrícolas con soporte NFT
/// Crea NFTs verificables para lotes agrícolas con metadata completa
#[program]
pub mod trace_contract {
    use super::*;

    /// Crear NFT de trazabilidad para un lote agrícola
    pub fn create_lot_nft(
        ctx: Context<CreateLotNft>,
        lot_id: String,
        name: String,
        symbol: String,
        uri: String,
        crop_type: String,
        farm_location: String,
        harvest_date: i64,
        quantity: u64,
        unit: String,
    ) -> Result<()> {
        let trace_account = &mut ctx.accounts.trace_account;
        let producer = &ctx.accounts.producer;
        let mint = &ctx.accounts.mint;
        let metadata = &ctx.accounts.metadata;
        let token_account = &ctx.accounts.token_account;

        // Validaciones
        require!(!lot_id.is_empty() && lot_id.len() <= 50, TraceError::InvalidLotId);
        require!(!name.is_empty() && name.len() <= 32, TraceError::InvalidName);
        require!(!symbol.is_empty() && symbol.len() <= 10, TraceError::InvalidSymbol);
        require!(!uri.is_empty(), TraceError::InvalidUri);
        require!(quantity > 0, TraceError::InvalidQuantity);

        // Inicializar cuenta de trazabilidad
        trace_account.lot_id = lot_id.clone();
        trace_account.producer = *producer.key;
        trace_account.mint = *mint.key;
        trace_account.metadata = *metadata.key;
        trace_account.crop_type = crop_type.clone();
        trace_account.farm_location = farm_location;
        trace_account.harvest_date = harvest_date;
        trace_account.quantity = quantity;
        trace_account.unit = unit.clone();
        trace_account.is_active = true;
        trace_account.created_at = Clock::get()?.unix_timestamp;
        trace_account.bump = ctx.bumps.trace_account;

        // Mint NFT (1 token único)
        token::mint_to(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                token::MintTo {
                    mint: mint.to_account_info(),
                    to: token_account.to_account_info(),
                    authority: producer.to_account_info(),
                },
            ),
            1,
        )?;

        // Crear metadata usando Metaplex
        let metadata_data = mpl_token_metadata::types::DataV2 {
            name: name.clone(),
            symbol: symbol.clone(),
            uri: uri.clone(),
            seller_fee_basis_points: 0,
            creators: Some(vec![mpl_token_metadata::types::Creator {
                address: *producer.key,
                verified: true,
                share: 100,
            }]),
            collection: None,
            uses: None,
        };

        metadata::create_metadata_accounts_v3(
            CpiContext::new(
                ctx.accounts.metadata_program.to_account_info(),
                CreateMetadataAccountsV3 {
                    metadata: metadata.to_account_info(),
                    mint: mint.to_account_info(),
                    mint_authority: producer.to_account_info(),
                    payer: producer.to_account_info(),
                    update_authority: producer.to_account_info(),
                    system_program: ctx.accounts.system_program.to_account_info(),
                    rent: ctx.accounts.rent.to_account_info(),
                },
            ),
            metadata_data,
            true,
            true,
            None,
        )?;

        // Emitir evento
        emit!(LotNftCreatedEvent {
            lot_id,
            producer: *producer.key,
            mint: *mint.key,
            metadata: *metadata.key,
            name,
            symbol,
            crop_type,
            quantity,
            unit,
        });

        Ok(())
    }

    /// Registrar evento agrícola en la trazabilidad
    pub fn log_agricultural_event(
        ctx: Context<LogEvent>,
        event_type: String,
        description: String,
        location: String,
        metadata: String,
    ) -> Result<()> {
        let trace_account = &mut ctx.accounts.trace_account;
        let producer = &ctx.accounts.producer;
        let event_account = &mut ctx.accounts.event_account;

        // Verificar autoridad
        require!(trace_account.producer == *producer.key, TraceError::Unauthorized);
        require!(trace_account.is_active, TraceError::TraceNotActive);

        // Validaciones
        require!(!event_type.is_empty(), TraceError::InvalidEventType);
        require!(!description.is_empty(), TraceError::InvalidDescription);

        // Crear evento
        let event_id = ctx.bumps.event_account;
        event_account.trace_account = *trace_account.to_account_info().key;
        event_account.event_type = event_type.clone();
        event_account.description = description.clone();
        event_account.location = location;
        event_account.metadata = metadata;
        event_account.timestamp = Clock::get()?.unix_timestamp;
        event_account.producer = *producer.key;
        event_account.bump = ctx.bumps.event_account;

        // Actualizar contador de eventos en trazabilidad
        trace_account.event_count += 1;
        trace_account.last_event_at = Some(Clock::get()?.unix_timestamp);

        // Emitir evento
        emit!(EventLoggedEvent {
            trace_account: *trace_account.to_account_info().key,
            event_type,
            description,
            producer: *producer.key,
            timestamp: event_account.timestamp,
        });

        Ok(())
    }

    /// Verificar trazabilidad completa de un lote
    pub fn verify_trace(ctx: Context<VerifyTrace>) -> Result<VerificationResult> {
        let trace_account = &ctx.accounts.trace_account;

        // Verificar que esté activo
        require!(trace_account.is_active, TraceError::TraceNotActive);

        let verification = VerificationResult {
            is_valid: true,
            lot_id: trace_account.lot_id.clone(),
            producer: trace_account.producer,
            mint: trace_account.mint,
            crop_type: trace_account.crop_type.clone(),
            quantity: trace_account.quantity,
            event_count: trace_account.event_count,
            created_at: trace_account.created_at,
            last_event_at: trace_account.last_event_at,
        };

        // Emitir evento de verificación
        emit!(TraceVerifiedEvent {
            lot_id: trace_account.lot_id.clone(),
            producer: trace_account.producer,
            is_valid: true,
            verification_time: Clock::get()?.unix_timestamp,
        });

        Ok(verification)
    }

    /// Actualizar metadata del NFT (solo productor)
    pub fn update_nft_metadata(
        ctx: Context<UpdateMetadata>,
        name: Option<String>,
        uri: Option<String>,
        new_quantity: Option<u64>,
    ) -> Result<()> {
        let trace_account = &mut ctx.accounts.trace_account;
        let producer = &ctx.accounts.producer;

        // Verificar autoridad
        require!(trace_account.producer == *producer.key, TraceError::Unauthorized);

        // Actualizar campos permitidos
        if let Some(name) = name {
            require!(!name.is_empty() && name.len() <= 32, TraceError::InvalidName);
            trace_account.name = name;
        }

        if let Some(uri) = uri {
            require!(!uri.is_empty(), TraceError::InvalidUri);
            trace_account.uri = uri;
        }

        if let Some(quantity) = new_quantity {
            require!(quantity > 0, TraceError::InvalidQuantity);
            trace_account.quantity = quantity;
        }

        trace_account.updated_at = Some(Clock::get()?.unix_timestamp);

        emit!(MetadataUpdatedEvent {
            lot_id: trace_account.lot_id.clone(),
            producer: *producer.key,
            updated_at: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }
}

/// Cuentas del programa
#[derive(Accounts)]
#[instruction(lot_id: String)]
pub struct CreateLotNft<'info> {
    #[account(
        init,
        payer = producer,
        space = TraceAccount::LEN,
        seeds = [
            b"trace",
            producer.key().as_ref(),
            lot_id.as_bytes()
        ],
        bump
    )]
    pub trace_account: Account<'info, TraceAccount>,

    #[account(
        init,
        payer = producer,
        mint::decimals = 0,
        mint::authority = producer,
        mint::freeze_authority = producer,
        seeds = [
            b"nft_mint",
            trace_account.key().as_ref()
        ],
        bump
    )]
    pub mint: Account<'info, Mint>,

    #[account(
        init,
        payer = producer,
        associated_token::mint = mint,
        associated_token::authority = producer,
    )]
    pub token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        address = mpl_token_metadata::ID,
    )]
    /// CHECK: Validated by Metaplex
    pub metadata: AccountInfo<'info>,

    #[account(mut)]
    pub producer: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub metadata_program: Program<'info, Metadata>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct LogEvent<'info> {
    #[account(
        mut,
        seeds = [
            b"trace",
            trace_account.producer.as_ref(),
            trace_account.lot_id.as_bytes()
        ],
        bump = trace_account.bump
    )]
    pub trace_account: Account<'info, TraceAccount>,

    #[account(
        init,
        payer = producer,
        space = EventAccount::LEN,
        seeds = [
            b"event",
            trace_account.key().as_ref(),
            &[trace_account.event_count as u8]
        ],
        bump
    )]
    pub event_account: Account<'info, EventAccount>,

    #[account(mut)]
    pub producer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct VerifyTrace<'info> {
    pub trace_account: Account<'info, TraceAccount>,
}

#[derive(Accounts)]
pub struct UpdateMetadata<'info> {
    #[account(
        mut,
        seeds = [
            b"trace",
            trace_account.producer.as_ref(),
            trace_account.lot_id.as_bytes()
        ],
        bump = trace_account.bump
    )]
    pub trace_account: Account<'info, TraceAccount>,

    #[account(mut)]
    pub producer: Signer<'info>,
}

/// Estructuras de datos
#[account]
pub struct TraceAccount {
    pub lot_id: String,              // ID del lote agrícola (max 50 chars)
    pub producer: Pubkey,            // Productor original
    pub mint: Pubkey,                // Mint address del NFT
    pub metadata: Pubkey,            // Metadata account del NFT
    pub crop_type: String,           // Tipo de cultivo (max 32 chars)
    pub farm_location: String,       // Ubicación de la finca (max 100 chars)
    pub harvest_date: i64,           // Fecha de cosecha
    pub quantity: u64,               // Cantidad producida
    pub unit: String,                // Unidad de medida (max 10 chars)
    pub is_active: bool,             // Estado de la trazabilidad
    pub event_count: u32,            // Número de eventos registrados
    pub created_at: i64,             // Timestamp de creación
    pub last_event_at: Option<i64>,  // Último evento registrado
    pub updated_at: Option<i64>,     // Última actualización
    pub bump: u8,                    // Bump para seeds
}

impl TraceAccount {
    pub const LEN: usize = 8 + // discriminator
        4 + 50 + // lot_id
        32 + // producer
        32 + // mint
        32 + // metadata
        4 + 32 + // crop_type
        4 + 100 + // farm_location
        8 + // harvest_date
        8 + // quantity
        4 + 10 + // unit
        1 + // is_active
        4 + // event_count
        8 + // created_at
        1 + 8 + // last_event_at (Option)
        1 + 8 + // updated_at (Option)
        1; // bump
}

#[account]
pub struct EventAccount {
    pub trace_account: Pubkey,       // Referencia a la trazabilidad
    pub event_type: String,          // Tipo de evento (max 32 chars)
    pub description: String,         // Descripción del evento (max 200 chars)
    pub location: String,            // Ubicación del evento (max 100 chars)
    pub metadata: String,            // Metadata adicional (max 500 chars)
    pub timestamp: i64,              // Timestamp del evento
    pub producer: Pubkey,            // Productor que registró el evento
    pub bump: u8,                    // Bump para seeds
}

impl EventAccount {
    pub const LEN: usize = 8 + // discriminator
        32 + // trace_account
        4 + 32 + // event_type
        4 + 200 + // description
        4 + 100 + // location
        4 + 500 + // metadata
        8 + // timestamp
        32 + // producer
        1; // bump
}

/// Resultado de verificación de trazabilidad
#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct VerificationResult {
    pub is_valid: bool,
    pub lot_id: String,
    pub producer: Pubkey,
    pub mint: Pubkey,
    pub crop_type: String,
    pub quantity: u64,
    pub event_count: u32,
    pub created_at: i64,
    pub last_event_at: Option<i64>,
}

/// Eventos
#[event]
pub struct LotNftCreatedEvent {
    pub lot_id: String,
    pub producer: Pubkey,
    pub mint: Pubkey,
    pub metadata: Pubkey,
    pub name: String,
    pub symbol: String,
    pub crop_type: String,
    pub quantity: u64,
    pub unit: String,
}

#[event]
pub struct EventLoggedEvent {
    pub trace_account: Pubkey,
    pub event_type: String,
    pub description: String,
    pub producer: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct TraceVerifiedEvent {
    pub lot_id: String,
    pub producer: Pubkey,
    pub is_valid: bool,
    pub verification_time: i64,
}

#[event]
pub struct MetadataUpdatedEvent {
    pub lot_id: String,
    pub producer: Pubkey,
    pub updated_at: i64,
}

/// Errores del programa
#[error_code]
pub enum TraceError {
    #[msg("Invalid lot ID")]
    InvalidLotId,
    #[msg("Invalid name")]
    InvalidName,
    #[msg("Invalid symbol")]
    InvalidSymbol,
    #[msg("Invalid URI")]
    InvalidUri,
    #[msg("Invalid quantity")]
    InvalidQuantity,
    #[msg("Invalid event type")]
    InvalidEventType,
    #[msg("Invalid description")]
    InvalidDescription,
    #[msg("Unauthorized access")]
    Unauthorized,
    #[msg("Trace not active")]
    TraceNotActive,
    #[msg("Invalid NFT data")]
    InvalidNftData,
}
