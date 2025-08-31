use anchor_lang::prelude::*;
use anchor_lang::solana_program::{
    system_instruction,
    program::invoke,
};
use anchor_spl::token::{self, Transfer, Token, TokenAccount};

declare_id!("Market111111111111111111111111111111111");

/// Programa de marketplace agrícola con sistema de escrow
/// Permite transacciones seguras entre productores y compradores
#[program]
pub mod market_contract {
    use super::*;

    /// Crear una nueva oferta de venta
    pub fn create_sale_offer(
        ctx: Context<CreateSaleOffer>,
        lot_id: String,
        price: u64,
        delivery_date: i64,
        quality_terms: String,
    ) -> Result<()> {
        let sale_offer = &mut ctx.accounts.sale_offer;
        let seller = &ctx.accounts.seller;
        let escrow_account = &ctx.accounts.escrow_account;

        // Validar inputs
        require!(!lot_id.is_empty(), MarketError::InvalidLotId);
        require!(lot_id.len() <= 100, MarketError::LotIdTooLong);
        require!(price > 0, MarketError::InvalidPrice);
        require!(!quality_terms.is_empty(), MarketError::InvalidTerms);

        // Inicializar la oferta de venta
        sale_offer.lot_id = lot_id.clone();
        sale_offer.seller = *seller.key;
        sale_offer.price = price;
        sale_offer.delivery_date = delivery_date;
        sale_offer.quality_terms = quality_terms;
        sale_offer.status = SaleStatus::Active;
        sale_offer.escrow_account = *escrow_account.key;
        sale_offer.created_at = Clock::get()?.unix_timestamp;
        sale_offer.bump = ctx.bumps.sale_offer;

        // Emitir evento
        emit!(SaleOfferCreatedEvent {
            lot_id,
            seller: *seller.key,
            price,
            escrow_account: *escrow_account.key,
        });

        Ok(())
    }

    /// Aceptar una oferta de venta (comprador)
    pub fn accept_offer(
        ctx: Context<AcceptOffer>,
        expected_price: u64,
    ) -> Result<()> {
        let sale_offer = &mut ctx.accounts.sale_offer;
        let buyer = &ctx.accounts.buyer;
        let escrow_account = &ctx.accounts.escrow_account;

        // Verificar que la oferta esté activa
        require!(sale_offer.status == SaleStatus::Active, MarketError::OfferNotActive);

        // Verificar precio
        require!(sale_offer.price == expected_price, MarketError::PriceMismatch);

        // Verificar que el escrow tenga fondos suficientes
        let escrow_balance = escrow_account.lamports();
        require!(escrow_balance >= sale_offer.price, MarketError::InsufficientFunds);

        // Actualizar estado de la oferta
        sale_offer.buyer = Some(*buyer.key);
        sale_offer.status = SaleStatus::Accepted;
        sale_offer.accepted_at = Some(Clock::get()?.unix_timestamp);

        // Emitir evento
        emit!(SaleOfferAcceptedEvent {
            lot_id: sale_offer.lot_id.clone(),
            seller: sale_offer.seller,
            buyer: *buyer.key,
            price: sale_offer.price,
        });

        Ok(())
    }

    /// Liberar fondos del escrow (después de confirmación de entrega)
    pub fn release_funds(ctx: Context<ReleaseFunds>) -> Result<()> {
        let sale_offer = &mut ctx.accounts.sale_offer;
        let seller = &ctx.accounts.seller;
        let buyer = &ctx.accounts.buyer;
        let escrow_account = &ctx.accounts.escrow_account;

        // Verificar estado
        require!(sale_offer.status == SaleStatus::Accepted, MarketError::InvalidStatus);

        // Verificar autoridades
        require!(sale_offer.seller == *seller.key, MarketError::UnauthorizedSeller);
        require!(sale_offer.buyer == Some(*buyer.key), MarketError::UnauthorizedBuyer);

        // Transferir fondos del escrow al seller
        let transfer_ix = system_instruction::transfer(
            &escrow_account.key(),
            &seller.key(),
            sale_offer.price,
        );

        invoke(
            &transfer_ix,
            &[
                escrow_account.to_account_info(),
                seller.to_account_info(),
            ],
        )?;

        // Actualizar estado
        sale_offer.status = SaleStatus::Completed;
        sale_offer.completed_at = Some(Clock::get()?.unix_timestamp);

        // Emitir evento
        emit!(FundsReleasedEvent {
            lot_id: sale_offer.lot_id.clone(),
            seller: sale_offer.seller,
            buyer: buyer.key(),
            amount: sale_offer.price,
        });

        Ok(())
    }

    /// Resolver disputa (solo autoridad del programa)
    pub fn resolve_dispute(
        ctx: Context<ResolveDispute>,
        winner: DisputeWinner,
        refund_amount: Option<u64>,
    ) -> Result<()> {
        let sale_offer = &mut ctx.accounts.sale_offer;
        let authority = &ctx.accounts.authority;
        let escrow_account = &ctx.accounts.escrow_account;

        // Verificar estado (debe estar en disputa)
        require!(sale_offer.status == SaleStatus::Disputed, MarketError::NotInDispute);

        // Verificar autoridad (por ahora, cualquier autoridad puede resolver)
        // En producción, esto debería ser una autoridad específica

        let refund_amount = refund_amount.unwrap_or(sale_offer.price);

        match winner {
            DisputeWinner::Seller => {
                // Devolver todo al seller
                let transfer_ix = system_instruction::transfer(
                    &escrow_account.key(),
                    &sale_offer.seller,
                    refund_amount,
                );

                invoke(
                    &transfer_ix,
                    &[
                        escrow_account.to_account_info(),
                        ctx.accounts.seller.to_account_info(),
                    ],
                )?;
            }
            DisputeWinner::Buyer => {
                // Devolver todo al buyer
                if let Some(buyer) = sale_offer.buyer {
                    let transfer_ix = system_instruction::transfer(
                        &escrow_account.key(),
                        &buyer,
                        refund_amount,
                    );

                    invoke(
                        &transfer_ix,
                        &[
                            escrow_account.to_account_info(),
                            ctx.accounts.buyer.to_account_info(),
                        ],
                    )?;
                }
            }
            DisputeWinner::Split => {
                // Dividir fondos
                let seller_amount = refund_amount / 2;
                let buyer_amount = refund_amount - seller_amount;

                // Transferir al seller
                let seller_transfer_ix = system_instruction::transfer(
                    &escrow_account.key(),
                    &sale_offer.seller,
                    seller_amount,
                );

                invoke(
                    &seller_transfer_ix,
                    &[
                        escrow_account.to_account_info(),
                        ctx.accounts.seller.to_account_info(),
                    ],
                )?;

                // Transferir al buyer
                if let Some(buyer) = sale_offer.buyer {
                    let buyer_transfer_ix = system_instruction::transfer(
                        &escrow_account.key(),
                        &buyer,
                        buyer_amount,
                    );

                    invoke(
                        &buyer_transfer_ix,
                        &[
                            escrow_account.to_account_info(),
                            ctx.accounts.buyer.to_account_info(),
                        ],
                    )?;
                }
            }
        }

        // Actualizar estado
        let winner_clone = winner.clone();
        sale_offer.status = SaleStatus::Resolved;
        sale_offer.dispute_resolution = Some(winner);
        sale_offer.resolved_at = Some(Clock::get()?.unix_timestamp);

        // Emitir evento
        emit!(DisputeResolvedEvent {
            lot_id: sale_offer.lot_id.clone(),
            winner: winner_clone,
            refund_amount,
        });

        Ok(())
    }

    /// Cancelar oferta de venta (solo el seller)
    pub fn cancel_offer(ctx: Context<CancelOffer>) -> Result<()> {
        let sale_offer = &mut ctx.accounts.sale_offer;
        let seller = &ctx.accounts.seller;

        // Verificar autoridad
        require!(sale_offer.seller == *seller.key, MarketError::UnauthorizedSeller);

        // Verificar que no esté aceptada
        require!(sale_offer.status == SaleStatus::Active, MarketError::CannotCancelAccepted);

        // Cancelar oferta
        sale_offer.status = SaleStatus::Cancelled;
        sale_offer.cancelled_at = Some(Clock::get()?.unix_timestamp);

        // Emitir evento
        emit!(SaleOfferCancelledEvent {
            lot_id: sale_offer.lot_id.clone(),
            seller: sale_offer.seller,
        });

        Ok(())
    }

    /// Depositar fondos en escrow
    pub fn deposit_to_escrow(
        ctx: Context<DepositToEscrow>,
        amount: u64,
    ) -> Result<()> {
        let buyer = &ctx.accounts.buyer;
        let escrow_account = &ctx.accounts.escrow_account;

        // Transferir fondos del buyer al escrow
        let transfer_ix = system_instruction::transfer(
            &buyer.key(),
            &escrow_account.key(),
            amount,
        );

        invoke(
            &transfer_ix,
            &[
                buyer.to_account_info(),
                escrow_account.to_account_info(),
            ],
        )?;

        // Emitir evento
        emit!(EscrowDepositEvent {
            buyer: *buyer.key,
            escrow_account: *escrow_account.key,
            amount,
        });

        Ok(())
    }
}

/// Cuentas del programa
#[derive(Accounts)]
#[instruction(lot_id: String)]
pub struct CreateSaleOffer<'info> {
    #[account(
        init,
        payer = seller,
        space = SaleOffer::LEN,
        seeds = [
            b"sale_offer",
            seller.key().as_ref(),
            lot_id.as_bytes()
        ],
        bump
    )]
    pub sale_offer: Account<'info, SaleOffer>,

    #[account(
        init,
        payer = seller,
        space = 0,
        seeds = [
            b"escrow",
            sale_offer.key().as_ref()
        ],
        bump
    )]
    pub escrow_account: SystemAccount<'info>,

    #[account(mut)]
    pub seller: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AcceptOffer<'info> {
    #[account(
        mut,
        seeds = [
            b"sale_offer",
            sale_offer.seller.as_ref(),
            sale_offer.lot_id.as_bytes()
        ],
        bump = sale_offer.bump
    )]
    pub sale_offer: Account<'info, SaleOffer>,

    /// CHECK: Validated in instruction
    pub escrow_account: AccountInfo<'info>,

    pub buyer: Signer<'info>,
}

#[derive(Accounts)]
pub struct ReleaseFunds<'info> {
    #[account(
        mut,
        seeds = [
            b"sale_offer",
            sale_offer.seller.as_ref(),
            sale_offer.lot_id.as_bytes()
        ],
        bump = sale_offer.bump
    )]
    pub sale_offer: Account<'info, SaleOffer>,

    /// CHECK: Seller account
    pub seller: AccountInfo<'info>,

    /// CHECK: Buyer account
    pub buyer: AccountInfo<'info>,

    /// CHECK: Escrow account
    #[account(mut)]
    pub escrow_account: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct ResolveDispute<'info> {
    #[account(
        mut,
        seeds = [
            b"sale_offer",
            sale_offer.seller.as_ref(),
            sale_offer.lot_id.as_bytes()
        ],
        bump = sale_offer.bump
    )]
    pub sale_offer: Account<'info, SaleOffer>,

    /// CHECK: Seller account
    pub seller: AccountInfo<'info>,

    /// CHECK: Buyer account
    pub buyer: AccountInfo<'info>,

    /// CHECK: Escrow account
    #[account(mut)]
    pub escrow_account: AccountInfo<'info>,

    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct CancelOffer<'info> {
    #[account(
        mut,
        seeds = [
            b"sale_offer",
            sale_offer.seller.as_ref(),
            sale_offer.lot_id.as_bytes()
        ],
        bump = sale_offer.bump
    )]
    pub sale_offer: Account<'info, SaleOffer>,

    pub seller: Signer<'info>,
}

#[derive(Accounts)]
pub struct DepositToEscrow<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,

    /// CHECK: Escrow account
    #[account(mut)]
    pub escrow_account: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

/// Estructuras de datos
#[account]
pub struct SaleOffer {
    pub lot_id: String,              // ID del lote (max 100 chars)
    pub seller: Pubkey,              // Vendedor
    pub buyer: Option<Pubkey>,       // Comprador (opcional)
    pub price: u64,                  // Precio en lamports
    pub delivery_date: i64,          // Fecha de entrega
    pub quality_terms: String,       // Términos de calidad
    pub status: SaleStatus,          // Estado de la oferta
    pub escrow_account: Pubkey,      // Cuenta de escrow
    pub created_at: i64,             // Fecha de creación
    pub accepted_at: Option<i64>,    // Fecha de aceptación
    pub completed_at: Option<i64>,   // Fecha de completación
    pub cancelled_at: Option<i64>,   // Fecha de cancelación
    pub resolved_at: Option<i64>,    // Fecha de resolución de disputa
    pub dispute_resolution: Option<DisputeWinner>, // Resolución de disputa
    pub bump: u8,                    // Bump para seeds
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq)]
pub enum SaleStatus {
    Active,
    Accepted,
    Completed,
    Cancelled,
    Disputed,
    Resolved,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub enum DisputeWinner {
    Seller,
    Buyer,
    Split,
}

impl SaleOffer {
    pub const LEN: usize = 8 + // discriminator
        4 + 100 + // lot_id
        32 + // seller
        1 + 32 + // buyer (Option)
        8 + // price
        8 + // delivery_date
        4 + 500 + // quality_terms
        1 + // status
        32 + // escrow_account
        8 + // created_at
        1 + 8 + // accepted_at (Option)
        1 + 8 + // completed_at (Option)
        1 + 8 + // cancelled_at (Option)
        1 + 8 + // resolved_at (Option)
        1 + 1 + // dispute_resolution (Option)
        1; // bump
}

/// Eventos
#[event]
pub struct SaleOfferCreatedEvent {
    pub lot_id: String,
    pub seller: Pubkey,
    pub price: u64,
    pub escrow_account: Pubkey,
}

#[event]
pub struct SaleOfferAcceptedEvent {
    pub lot_id: String,
    pub seller: Pubkey,
    pub buyer: Pubkey,
    pub price: u64,
}

#[event]
pub struct FundsReleasedEvent {
    pub lot_id: String,
    pub seller: Pubkey,
    pub buyer: Pubkey,
    pub amount: u64,
}

#[event]
pub struct DisputeResolvedEvent {
    pub lot_id: String,
    pub winner: DisputeWinner,
    pub refund_amount: u64,
}

#[event]
pub struct SaleOfferCancelledEvent {
    pub lot_id: String,
    pub seller: Pubkey,
}

#[event]
pub struct EscrowDepositEvent {
    pub buyer: Pubkey,
    pub escrow_account: Pubkey,
    pub amount: u64,
}

/// Errores del programa
#[error_code]
pub enum MarketError {
    #[msg("Invalid lot ID")]
    InvalidLotId,
    #[msg("Lot ID too long")]
    LotIdTooLong,
    #[msg("Invalid price")]
    InvalidPrice,
    #[msg("Invalid terms")]
    InvalidTerms,
    #[msg("Offer not active")]
    OfferNotActive,
    #[msg("Price mismatch")]
    PriceMismatch,
    #[msg("Insufficient funds in escrow")]
    InsufficientFunds,
    #[msg("Invalid status for operation")]
    InvalidStatus,
    #[msg("Unauthorized seller")]
    UnauthorizedSeller,
    #[msg("Unauthorized buyer")]
    UnauthorizedBuyer,
    #[msg("Not in dispute")]
    NotInDispute,
    #[msg("Cannot cancel accepted offer")]
    CannotCancelAccepted,
}
