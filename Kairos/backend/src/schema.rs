// @generated automatically by Diesel CLI.

pub mod sql_types {
    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "bid_status_enum"))]
    pub struct BidStatusEnum;

    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "contract_status_enum"))]
    pub struct ContractStatusEnum;

    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "crop_type_enum"))]
    pub struct CropTypeEnum;

    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "event_type_enum"))]
    pub struct EventTypeEnum;

    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "language_enum"))]
    pub struct LanguageEnum;

    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "lot_status_enum"))]
    pub struct LotStatusEnum;

    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "offer_status_enum"))]
    pub struct OfferStatusEnum;

    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "payment_method_enum"))]
    pub struct PaymentMethodEnum;

    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "point", schema = "pg_catalog"))]
    pub struct Point;

    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "producer_status_enum"))]
    pub struct ProducerStatusEnum;

    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "purchase_status_enum"))]
    pub struct PurchaseStatusEnum;
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;

    auth_events (id) {
        id -> Uuid,
        user_id -> Nullable<Uuid>,
        event_type -> Text,
        jti -> Nullable<Text>,
        ip -> Nullable<Text>,
        user_agent -> Nullable<Text>,
        details -> Nullable<Jsonb>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;
    use super::sql_types::BidStatusEnum;

    bids (id) {
        id -> Uuid,
        consumer_id -> Uuid,
        offer_id -> Nullable<Uuid>,
        quantity -> Numeric,
        offered_price -> Numeric,
        currency -> Text,
        proposed_delivery_date -> Nullable<Date>,
        proposed_delivery_location -> Nullable<Text>,
        special_requirements -> Nullable<Text>,
        status -> BidStatusEnum,
        is_counter_offer -> Bool,
        blockchain_tx_hash -> Nullable<Text>,
        on_chain_status -> Nullable<Text>,
        quality_score -> Nullable<Numeric>,
        urgency_level -> Nullable<Text>,
        metadata -> Nullable<Jsonb>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;
    use super::sql_types::LanguageEnum;

    consumers (id) {
        id -> Uuid,
        full_name -> Text,
        email -> Text,
        password_hash -> Text,
        phone -> Nullable<Text>,
        language_preference -> LanguageEnum,
        is_active -> Bool,
        email_verified -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;
    use super::sql_types::ContractStatusEnum;

    contracts (id) {
        id -> Uuid,
        offer_id -> Uuid,
        bid_id -> Uuid,
        lot_id -> Uuid,
        producer_id -> Uuid,
        consumer_id -> Uuid,
        agreed_quantity -> Numeric,
        agreed_price -> Numeric,
        agreed_currency -> Text,
        agreed_delivery_date -> Date,
        agreed_delivery_location -> Nullable<Text>,
        agreed_payment_terms -> Nullable<Text>,
        status -> ContractStatusEnum,
        contract_number -> Nullable<Text>,
        nft_mint_address -> Nullable<Text>,
        nft_metadata_uri -> Nullable<Text>,
        blockchain_tx_hash -> Nullable<Text>,
        on_chain_status -> Nullable<Text>,
        contract_risk_score -> Nullable<Numeric>,
        predicted_performance -> Nullable<Numeric>,
        terms_and_conditions -> Nullable<Jsonb>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        signed_at -> Nullable<Timestamptz>,
        completed_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;

    email_verification_tokens (id) {
        id -> Uuid,
        user_id -> Uuid,
        token_hash -> Text,
        created_at -> Timestamptz,
        expires_at -> Timestamptz,
        used_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;
    use super::sql_types::EventTypeEnum;
    use super::sql_types::Point;

    events (id) {
        id -> Uuid,
        lot_id -> Uuid,
        event_type -> EventTypeEnum,
        description -> Nullable<Text>,
        event_location -> Nullable<Text>,
        coordinates -> Nullable<Point>,
        metadata -> Nullable<Jsonb>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;
    use super::sql_types::CropTypeEnum;
    use super::sql_types::LotStatusEnum;
    use super::sql_types::Point;

    lots (id) {
        id -> Uuid,
        producer_id -> Uuid,
        lot_code -> Text,
        product_name -> Text,
        crop_type -> CropTypeEnum,
        estimated_quantity -> Numeric,
        unit_of_measure -> Text,
        estimated_harvest_date -> Date,
        actual_harvest_date -> Nullable<Date>,
        current_status -> LotStatusEnum,
        additional_description -> Nullable<Text>,
        location_coordinates -> Nullable<Point>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;

    market_analytics (id) {
        id -> Uuid,
        product_type -> Text,
        region -> Nullable<Text>,
        date -> Date,
        average_price -> Nullable<Numeric>,
        price_volatility -> Nullable<Numeric>,
        total_volume -> Nullable<Numeric>,
        active_offers -> Nullable<Int4>,
        active_bids -> Nullable<Int4>,
        temperature_avg -> Nullable<Numeric>,
        humidity_avg -> Nullable<Numeric>,
        rainfall_mm -> Nullable<Numeric>,
        demand_trend -> Nullable<Text>,
        supply_trend -> Nullable<Text>,
        predicted_price -> Nullable<Numeric>,
        data_source -> Nullable<Text>,
        confidence_score -> Nullable<Numeric>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;
    use super::sql_types::OfferStatusEnum;

    offers (id) {
        id -> Uuid,
        lot_id -> Uuid,
        producer_id -> Uuid,
        title -> Text,
        description -> Nullable<Text>,
        base_price -> Numeric,
        currency -> Text,
        minimum_order_quantity -> Nullable<Numeric>,
        unit_of_measure -> Text,
        payment_terms -> Nullable<Text>,
        delivery_terms -> Nullable<Text>,
        delivery_location -> Nullable<Text>,
        estimated_delivery_date -> Nullable<Date>,
        status -> OfferStatusEnum,
        is_negotiable -> Bool,
        expires_at -> Nullable<Timestamptz>,
        blockchain_tx_hash -> Nullable<Text>,
        smart_contract_address -> Nullable<Text>,
        on_chain_status -> Nullable<Text>,
        ml_score -> Nullable<Numeric>,
        predicted_demand -> Nullable<Numeric>,
        market_trend -> Nullable<Text>,
        metadata -> Nullable<Jsonb>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;

    password_reset_tokens (id) {
        id -> Uuid,
        user_id -> Uuid,
        token_hash -> Text,
        created_at -> Timestamptz,
        expires_at -> Timestamptz,
        used_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;
    use super::sql_types::LanguageEnum;
    use super::sql_types::ProducerStatusEnum;

    producers (id) {
        id -> Uuid,
        full_name -> Text,
        email -> Text,
        password_hash -> Text,
        farm_name -> Nullable<Text>,
        phone -> Nullable<Text>,
        language_preference -> LanguageEnum,
        is_active -> Bool,
        email_verified -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        status -> ProducerStatusEnum,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;
    use super::sql_types::PurchaseStatusEnum;
    use super::sql_types::PaymentMethodEnum;

    purchases (id) {
        id -> Uuid,
        consumer_id -> Uuid,
        lot_id -> Uuid,
        quantity -> Numeric,
        unit_price -> Numeric,
        total_amount -> Numeric,
        purchase_status -> PurchaseStatusEnum,
        payment_method -> Nullable<PaymentMethodEnum>,
        payment_reference -> Nullable<Text>,
        shipping_address -> Nullable<Text>,
        delivery_notes -> Nullable<Text>,
        transporter_id -> Nullable<Uuid>,
        estimated_delivery_date -> Nullable<Date>,
        actual_delivery_date -> Nullable<Date>,
        tracking_number -> Nullable<Text>,
        special_instructions -> Nullable<Text>,
        metadata -> Nullable<Jsonb>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;

    refresh_tokens (id) {
        id -> Uuid,
        user_id -> Uuid,
        token_hash -> Text,
        jti -> Text,
        parent_jti -> Nullable<Text>,
        user_agent -> Nullable<Text>,
        ip -> Nullable<Text>,
        created_at -> Timestamptz,
        last_used_at -> Nullable<Timestamptz>,
        expires_at -> Timestamptz,
        revoked_at -> Nullable<Timestamptz>,
        revoked_reason -> Nullable<Text>,
        role -> Text,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;

    transactions (id) {
        id -> Uuid,
        contract_id -> Uuid,
        lot_id -> Uuid,
        transaction_type -> Text,
        quantity -> Numeric,
        unit_price -> Numeric,
        total_amount -> Numeric,
        currency -> Text,
        payment_method -> Nullable<Text>,
        payment_reference -> Nullable<Text>,
        payment_status -> Nullable<Text>,
        delivery_status -> Nullable<Text>,
        delivered_at -> Nullable<Timestamptz>,
        delivery_notes -> Nullable<Text>,
        blockchain_tx_hash -> Nullable<Text>,
        nft_transfer_tx_hash -> Nullable<Text>,
        on_chain_status -> Nullable<Text>,
        transaction_score -> Nullable<Numeric>,
        market_impact -> Nullable<Text>,
        metadata -> Nullable<Jsonb>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        completed_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::schema::sql_types::*;
    use super::sql_types::LanguageEnum;

    transporters (id) {
        id -> Uuid,
        full_name -> Text,
        email -> Text,
        password_hash -> Text,
        phone -> Nullable<Text>,
        language_preference -> LanguageEnum,
        is_active -> Bool,
        email_verified -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::joinable!(bids -> consumers (consumer_id));
diesel::joinable!(bids -> offers (offer_id));
diesel::joinable!(contracts -> bids (bid_id));
diesel::joinable!(contracts -> consumers (consumer_id));
diesel::joinable!(contracts -> lots (lot_id));
diesel::joinable!(contracts -> offers (offer_id));
diesel::joinable!(contracts -> producers (producer_id));
diesel::joinable!(email_verification_tokens -> producers (user_id));
diesel::joinable!(events -> lots (lot_id));
diesel::joinable!(lots -> producers (producer_id));
diesel::joinable!(offers -> lots (lot_id));
diesel::joinable!(offers -> producers (producer_id));
diesel::joinable!(password_reset_tokens -> producers (user_id));
diesel::joinable!(purchases -> consumers (consumer_id));
diesel::joinable!(purchases -> lots (lot_id));
diesel::joinable!(purchases -> transporters (transporter_id));
diesel::joinable!(transactions -> contracts (contract_id));
diesel::joinable!(transactions -> lots (lot_id));

diesel::allow_tables_to_appear_in_same_query!(
    auth_events,
    bids,
    consumers,
    contracts,
    email_verification_tokens,
    events,
    lots,
    market_analytics,
    offers,
    password_reset_tokens,
    producers,
    purchases,
    refresh_tokens,
    transactions,
    transporters,
);
