use actix_web::web;
use actix_web::web::ServiceConfig;

use crate::{
    auth::handlers::{login, register, me, logout, logout_all},
    auth::middleware::{ProducerAuthMiddleware, RoleGuard},
    config::AppConfig,
            handlers::{
        events::{create_event, delete_event, get_event, update_event},
        lots::{create_lot, delete_lot, get_lot, list_lots, update_lot},
        public::{get_lot_by_code, get_lot_events, health},
        tokens::refresh,
        blockchain::{
            transactions::{process_lot_sale, verify_transaction, transfer_lot_ownership},
            wallet::{validate_wallet, get_wallet_info, get_wallet_balance, get_network_stats},
            network::{get_network_status, blockchain_health_check, get_blockchain_capabilities},
            nft::{create_lot_nft, update_nft_metadata, get_lot_nft, get_producer_nfts},
            trace::{log_agricultural_event, verify_lot_trace, get_lot_trace_events, get_public_lot_trace},
            producer::{get_producer_stats, create_lot_nft as create_producer_nft, get_producer_nfts as get_producer_nfts_real},
            consumer::{get_consumer_stats, verify_product, get_verification_history, claim_rewards},
            transporter::{get_transporter_stats, register_shipment, get_transporter_shipments, claim_incentives},
            admin::{get_blockchain_stats, deploy_contract, get_deployed_contracts, configure_rewards_pool, get_analytics_metrics},
        },
    },
};

pub fn configure(cfg: &mut ServiceConfig, config: &AppConfig) {
    let debug_enabled = config.debug_enabled;
    cfg
        // Healthcheck sin autenticación
        .route("/health", web::get().to(health))
        // Autenticación (un único scope)
        .service(
            web::scope("/auth")
                .route("/login", web::post().to(login))
                .route("/register", web::post().to(register))
                .route("/register_as", web::post().to(crate::auth::handlers::register_as))
                .route("/refresh", web::post().to(refresh))
                // Alias de especificación (dev)
                .route("/verify-email", web::post().to(crate::auth::handlers::verify_email_token_only_post))
                .route("/forgot-password", web::post().to(crate::auth::handlers::forgot_password_by_email))
                .route("/reset-password", web::post().to(crate::auth::handlers::reset_password_by_token))
                // Protegidos por token
                .service(
                    web::resource("/me")
                        .wrap(crate::auth::middleware::AuthMiddleware)
                        .route(web::get().to(me)),
                )
                .service(
                    web::resource("/logout")
                        .wrap(crate::auth::middleware::AuthMiddleware)
                        .route(web::post().to(logout)),
                )
                .service(
                    web::resource("/logout_all")
                        .wrap(crate::auth::middleware::AuthMiddleware)
                        .route(web::post().to(logout_all)),
                )
        )
        .service(
            web::scope("/public/auth")
                .route("/send_verification", web::post().to(crate::handlers::public::send_email_verification))
                .route("/verify", web::get().to(crate::handlers::public::verify_email_get))
                .route("/verify", web::post().to(crate::handlers::public::verify_email_post))
                .route("/forgot_password", web::post().to(crate::handlers::public::send_password_reset))
                .route("/reset_password", web::post().to(crate::handlers::public::reset_password)),
        )
        // Producer-only: /lots y eventos anidados
        .service(
            web::scope("/lots")
                .wrap(ProducerAuthMiddleware)
                .wrap(RoleGuard::allow(&["producer"]))
                .route("", web::post().to(create_lot))
                .route("", web::get().to(list_lots))
                .route("/{id}", web::get().to(get_lot))
                .route("/{id}", web::put().to(update_lot))
                .route("/{id}", web::delete().to(delete_lot))
                // Rutas de eventos anidadas bajo un lote
                .route("/{lot_id}/events", web::post().to(create_event))
                .route("/{lot_id}/events/{event_id}", web::get().to(get_event))
                .route("/{lot_id}/events/{event_id}", web::put().to(update_event))
                .route("/{lot_id}/events/{event_id}", web::delete().to(delete_event)),
        )
        // Transporter-only: /shipments (skeleton mínimo GET/PUT, resto según handlers existentes)
        .service(
            web::scope("/shipments")
                .wrap(crate::auth::middleware::AuthMiddleware)
                .wrap(RoleGuard::allow(&["transporter"]))
                .route("", web::get().to(crate::handlers::shipments::list_shipments))
                .route("/{id}", web::get().to(crate::handlers::shipments::get_shipment))
                .route("/{id}", web::put().to(crate::handlers::shipments::update_shipment)),
        )
        // Consumer: /purchases (POST) y /purchases/mine (GET)
        .service(
            web::scope("/purchases")
                .wrap(crate::auth::middleware::AuthMiddleware)
                .wrap(RoleGuard::allow(&["consumer"]))
                .route("", web::post().to(crate::handlers::purchases::create_purchase))
                .route("/mine", web::get().to(crate::handlers::purchases::list_purchases)),
        )
        // Admin-only: /configs/*, /reports/*, /logs/* (skeletons existentes)
        .service(
            web::scope("/configs")
                .wrap(crate::auth::middleware::AuthMiddleware)
                .wrap(RoleGuard::allow(&["admin"]))
                .route("", web::get().to(crate::handlers::admin::list_configs))
        )
        .service(
            web::scope("/reports")
                .wrap(crate::auth::middleware::AuthMiddleware)
                .wrap(RoleGuard::allow(&["admin"]))
                .route("", web::get().to(crate::handlers::admin::list_reports)),
        )
        .service(
            web::scope("/logs")
                .wrap(crate::auth::middleware::AuthMiddleware)
                .wrap(RoleGuard::allow(&["admin"]))
                .route("", web::get().to(crate::handlers::admin::list_logs))
                .route("/auth_events", web::get().to(crate::handlers::admin::list_auth_events)),
        )
        // Endpoints de depuración (admin-only y habilitados por flag)
        .service(
            web::scope("/debug")
                .wrap(crate::auth::middleware::AuthMiddleware)
                .wrap(RoleGuard::allow(&["admin"]))
                .guard(actix_web::guard::fn_guard(move |_| debug_enabled))
                .route("/routes", web::get().to(crate::handlers::debug::debug_routes))
                .route("/config", web::get().to(crate::handlers::debug::debug_config))
                .route("/last_errors", web::get().to(crate::handlers::debug::debug_last_errors))
                .route("/echo", web::post().to(crate::handlers::debug::debug_echo))
                .route("/metrics", web::get().to(crate::handlers::debug::debug_metrics))
                .route("/health/auth", web::get().to(crate::handlers::admin::health_auth))
                .route("/flow", web::post().to(crate::handlers::debug::debug_flow))
        )
        // Rutas públicas existentes
        .service(
            web::scope("/public")
            .route("/lots/{code}", web::get().to(get_lot_by_code))
            .route("/lots/{code}/events", web::get().to(get_lot_events)),
        )
        // Rutas blockchain (requieren autenticación)
        .service(
            web::scope("/blockchain")
                .wrap(crate::auth::middleware::AuthMiddleware)
                // Transacciones comerciales
                .route("/lots/sale", web::post().to(process_lot_sale))
                .route("/lots/transfer", web::post().to(transfer_lot_ownership))
                .route("/transactions/{signature}/status", web::get().to(verify_transaction))
                // Operaciones de wallet
                .route("/wallet/validate", web::post().to(validate_wallet))
                .route("/wallet/{address}/info", web::get().to(get_wallet_info))
                .route("/wallet/{address}/balance", web::get().to(get_wallet_balance))
                .route("/network/stats", web::get().to(get_network_stats))
                // Información de red
                .route("/network/status", web::get().to(get_network_status))
                .route("/health", web::get().to(blockchain_health_check))
                .route("/capabilities", web::get().to(get_blockchain_capabilities))
                // NFTs para lotes agrícolas
                .route("/nft/lots", web::post().to(create_lot_nft))
                .route("/nft/lots/{lot_id}/metadata", web::put().to(update_nft_metadata))
                .route("/nft/lots/{lot_id}", web::get().to(get_lot_nft))
                .route("/nft/producer/{producer_wallet}", web::get().to(get_producer_nfts))
                .route("/nfts", web::get().to(crate::handlers::blockchain::nft::get_user_nfts))
                .route("/transactions", web::get().to(crate::handlers::blockchain::transactions::get_user_transactions))
                // Trazabilidad y eventos agrícolas
                .route("/trace/events", web::post().to(log_agricultural_event))
                .route("/trace/verify", web::post().to(verify_lot_trace))
                .route("/trace/lots/{lot_id}/events", web::get().to(get_lot_trace_events))
                // Producer-specific endpoints
                .service(
                    web::scope("/producer")
                        .wrap(RoleGuard::allow(&["producer"]))
                        .route("/stats", web::get().to(get_producer_stats))
                        .route("/create-nft", web::post().to(create_producer_nft))
                        .route("/nfts", web::get().to(get_producer_nfts_real))
                )
                // Consumer-specific endpoints
                .service(
                    web::scope("/consumer")
                        .wrap(RoleGuard::allow(&["consumer"]))
                        .route("/stats", web::get().to(get_consumer_stats))
                        .route("/verify-product", web::post().to(verify_product))
                        .route("/verification-history", web::get().to(get_verification_history))
                        .route("/claim-rewards", web::post().to(claim_rewards))
                )
                // Transporter-specific endpoints
                .service(
                    web::scope("/transporter")
                        .wrap(RoleGuard::allow(&["transporter"]))
                        .route("/stats", web::get().to(get_transporter_stats))
                        .route("/register-shipment", web::post().to(register_shipment))
                        .route("/shipments", web::get().to(get_transporter_shipments))
                        .route("/claim-incentives", web::post().to(claim_incentives))
                )
                // Admin-specific endpoints
                .service(
                    web::scope("/admin")
                        .wrap(RoleGuard::allow(&["admin"]))
                        .route("/blockchain-stats", web::get().to(get_blockchain_stats))
                        .route("/deploy-contract", web::post().to(deploy_contract))
                        .route("/contracts", web::get().to(get_deployed_contracts))
                        .route("/configure-rewards", web::post().to(configure_rewards_pool))
                        .route("/analytics", web::get().to(get_analytics_metrics))
                ),
        )
        // API pública para trazabilidad (sin autenticación)
        .service(
            web::scope("/public/blockchain")
                .route("/trace/lots/{lot_id}", web::get().to(get_public_lot_trace)),
        );
} 