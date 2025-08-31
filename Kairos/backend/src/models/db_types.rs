use diesel::deserialize::{self, FromSql};
use diesel::pg::Pg;
use diesel::serialize::{self, IsNull, Output, ToSql};
use diesel::backend::Backend;
use serde::{Deserialize, Serialize};
use std::io::Write;
// Ruta corregida al schema
use crate::schema::sql_types;
// use diesel::expression::AsExpression; // Se usará la ruta completa

// Implementación manual para EventType (alineado a DB)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, diesel::AsExpression, diesel::FromSqlRow)]
#[diesel(sql_type = sql_types::EventTypeEnum)]
pub enum EventType {
    LotRegistered,
    FertilizerApplication,
    Irrigation,
    PestControl,
    HarvestStarted,
    HarvestCompleted,
    LotUpdated,
    QualityInspection,
}

impl ToSql<sql_types::EventTypeEnum, Pg> for EventType {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        match *self {
            EventType::LotRegistered => out.write_all(b"LOT_REGISTERED")?,
            EventType::FertilizerApplication => out.write_all(b"FERTILIZER_APPLICATION")?,
            EventType::Irrigation => out.write_all(b"IRRIGATION")?,
            EventType::PestControl => out.write_all(b"PEST_CONTROL")?,
            EventType::HarvestStarted => out.write_all(b"HARVEST_STARTED")?,
            EventType::HarvestCompleted => out.write_all(b"HARVEST_COMPLETED")?,
            EventType::LotUpdated => out.write_all(b"LOT_UPDATED")?,
            EventType::QualityInspection => out.write_all(b"QUALITY_INSPECTION")?,
        }
        Ok(IsNull::No)
    }
}

impl FromSql<sql_types::EventTypeEnum, Pg> for EventType {
    fn from_sql(bytes: <Pg as Backend>::RawValue<'_>) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"LOT_REGISTERED" => Ok(EventType::LotRegistered),
            b"FERTILIZER_APPLICATION" => Ok(EventType::FertilizerApplication),
            b"IRRIGATION" => Ok(EventType::Irrigation),
            b"PEST_CONTROL" => Ok(EventType::PestControl),
            b"HARVEST_STARTED" => Ok(EventType::HarvestStarted),
            b"HARVEST_COMPLETED" => Ok(EventType::HarvestCompleted),
            b"LOT_UPDATED" => Ok(EventType::LotUpdated),
            b"QUALITY_INSPECTION" => Ok(EventType::QualityInspection),
            _ => Err("Unrecognized enum variant".into()),
        }
    }
}

/*
// Role
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, diesel::AsExpression)]
#[diesel(sql_type = sql_types::RoleEnum)]
pub enum Role {
    Admin,
    Producer,
    User,
}

impl ToSql<sql_types::RoleEnum, Pg> for Role {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        match *self {
            Role::Admin => out.write_all(b"Admin")?,
            Role::Producer => out.write_all(b"Producer")?,
            Role::User => out.write_all(b"User")?,
        }
        Ok(IsNull::No)
    }
}

impl FromSql<sql_types::RoleEnum, Pg> for Role {
    fn from_sql(bytes: diesel::backend::RawValue<'_, Pg>) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"Admin" => Ok(Role::Admin),
            b"Producer" => Ok(Role::Producer),
            b"User" => Ok(Role::User),
            _ => Err("Unrecognized enum variant".into()),
        }
    }
}
*/

// CropType (alineado a DB)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, diesel::AsExpression, diesel::FromSqlRow)]
#[diesel(sql_type = sql_types::CropTypeEnum)]
pub enum CropType {
    Conventional,
    AgroecologicalUncertified,
    OrganicCertified,
    Hydroponic,
}

impl ToSql<sql_types::CropTypeEnum, Pg> for CropType {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        match *self {
            CropType::Conventional => out.write_all(b"CONVENTIONAL")?,
            CropType::AgroecologicalUncertified => out.write_all(b"AGROECOLOGICAL_UNCERTIFIED")?,
            CropType::OrganicCertified => out.write_all(b"ORGANIC_CERTIFIED")?,
            CropType::Hydroponic => out.write_all(b"HYDROPONIC")?,
        }
        Ok(IsNull::No)
    }
}

impl FromSql<sql_types::CropTypeEnum, Pg> for CropType {
    fn from_sql(bytes: <Pg as Backend>::RawValue<'_>) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"CONVENTIONAL" => Ok(CropType::Conventional),
            b"AGROECOLOGICAL_UNCERTIFIED" => Ok(CropType::AgroecologicalUncertified),
            b"ORGANIC_CERTIFIED" => Ok(CropType::OrganicCertified),
            b"HYDROPONIC" => Ok(CropType::Hydroponic),
            _ => Err("Unrecognized enum variant".into()),
        }
    }
}

// LotStatus (alineado a DB)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, diesel::AsExpression, diesel::FromSqlRow)]
#[diesel(sql_type = sql_types::LotStatusEnum)]
pub enum LotStatus {
    Registered,
    Growing,
    ReadyForHarvest,
    Harvested,
    Sold,
    Cancelled,
}

impl ToSql<sql_types::LotStatusEnum, Pg> for LotStatus {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        match *self {
            LotStatus::Registered => out.write_all(b"REGISTERED")?,
            LotStatus::Growing => out.write_all(b"GROWING")?,
            LotStatus::ReadyForHarvest => out.write_all(b"READY_FOR_HARVEST")?,
            LotStatus::Harvested => out.write_all(b"HARVESTED")?,
            LotStatus::Sold => out.write_all(b"SOLD")?,
            LotStatus::Cancelled => out.write_all(b"CANCELLED")?,
        }
        Ok(IsNull::No)
    }
}

impl FromSql<sql_types::LotStatusEnum, Pg> for LotStatus {
    fn from_sql(bytes: <Pg as Backend>::RawValue<'_>) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"REGISTERED" => Ok(LotStatus::Registered),
            b"GROWING" => Ok(LotStatus::Growing),
            b"READY_FOR_HARVEST" => Ok(LotStatus::ReadyForHarvest),
            b"HARVESTED" => Ok(LotStatus::Harvested),
            b"SOLD" => Ok(LotStatus::Sold),
            b"CANCELLED" => Ok(LotStatus::Cancelled),
            _ => Err("Unrecognized enum variant".into()),
        }
    }
}

// ProducerStatus
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, diesel::AsExpression, diesel::FromSqlRow)]
#[diesel(sql_type = sql_types::ProducerStatusEnum)]
pub enum ProducerStatus {
    Pending,
    Approved,
    Rejected,
}

impl ToSql<sql_types::ProducerStatusEnum, Pg> for ProducerStatus {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        match *self {
            // En la DB el enum es lowercase: 'pending' | 'approved' | 'rejected'
            ProducerStatus::Pending => out.write_all(b"pending")?,
            ProducerStatus::Approved => out.write_all(b"approved")?,
            ProducerStatus::Rejected => out.write_all(b"rejected")?,
        }
        Ok(IsNull::No)
    }
}

impl FromSql<sql_types::ProducerStatusEnum, Pg> for ProducerStatus {
    fn from_sql(bytes: <Pg as Backend>::RawValue<'_>) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"pending" => Ok(ProducerStatus::Pending),
            b"approved" => Ok(ProducerStatus::Approved),
            b"rejected" => Ok(ProducerStatus::Rejected),
            _ => Err("Unrecognized enum variant".into()),
        }
    }
}

// Language
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, diesel::AsExpression, diesel::FromSqlRow)]
#[diesel(sql_type = sql_types::LanguageEnum)]
pub enum Language {
    Spanish,
    Portuguese,
    English,
}

impl ToSql<sql_types::LanguageEnum, Pg> for Language {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        match *self {
            // El enum en la base de datos usa códigos: 'es', 'pt', 'en'
            Language::Spanish => out.write_all(b"es")?,
            Language::Portuguese => out.write_all(b"pt")?,
            Language::English => out.write_all(b"en")?,
        }
        Ok(IsNull::No)
    }
}

impl FromSql<sql_types::LanguageEnum, Pg> for Language {
    fn from_sql(bytes: <Pg as Backend>::RawValue<'_>) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"es" => Ok(Language::Spanish),
            b"pt" => Ok(Language::Portuguese),
            b"en" => Ok(Language::English),
            _ => Err("Unrecognized enum variant".into()),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, diesel::AsExpression, diesel::FromSqlRow)]
#[diesel(sql_type = sql_types::Point)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl ToSql<sql_types::Point, Pg> for Point {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        write!(out, "({},{})", self.x, self.y)?;
        Ok(IsNull::No)
    }
}

impl FromSql<sql_types::Point, Pg> for Point {
    fn from_sql(bytes: <Pg as Backend>::RawValue<'_>) -> deserialize::Result<Self> {
        let s = std::str::from_utf8(bytes.as_bytes())?;
        let s = &s[1..s.len() - 1]; // Remove parentheses
        let mut parts = s.split(',');
        let x = parts.next().ok_or("Invalid Point format")?.parse::<f64>()?;
        let y = parts.next().ok_or("Invalid Point format")?.parse::<f64>()?;
        Ok(Point { x, y })
    }
}

// Implementaciones `From` para convertir desde tipos de `kairos-common`

use kairos_common as common;

impl From<common::EventType> for EventType {
    fn from(common_enum: common::EventType) -> Self {
        match common_enum {
            common::EventType::Planting => EventType::LotRegistered,
            common::EventType::Fertilization => EventType::FertilizerApplication,
            common::EventType::Irrigation => EventType::Irrigation,
            common::EventType::PestControl => EventType::PestControl,
            common::EventType::Harvest => EventType::HarvestCompleted,
            common::EventType::Other => EventType::LotUpdated,
        }
    }
}

impl From<common::CropType> for CropType {
    fn from(common_enum: common::CropType) -> Self {
        match common_enum {
            // Mapeo provisional mientras se alinea kairos-common con el esquema
            common::CropType::Grain => CropType::Conventional,
            common::CropType::Vegetable => CropType::Conventional,
            common::CropType::Fruit => CropType::Conventional,
            common::CropType::Other => CropType::Conventional,
        }
    }
}

impl From<common::LotStatus> for LotStatus {
    fn from(common_enum: common::LotStatus) -> Self {
        match common_enum {
            common::LotStatus::Registered => LotStatus::Registered,
            common::LotStatus::InProgress => LotStatus::Growing,
            common::LotStatus::Harvested => LotStatus::Harvested,
            common::LotStatus::Completed => LotStatus::Sold,
            common::LotStatus::Cancelled => LotStatus::Cancelled,
        }
    }
}

impl From<common::ProducerStatus> for ProducerStatus {
    fn from(common_enum: common::ProducerStatus) -> Self {
        match common_enum {
            common::ProducerStatus::Pending => ProducerStatus::Pending,
            common::ProducerStatus::Approved => ProducerStatus::Approved,
            common::ProducerStatus::Rejected => ProducerStatus::Rejected,
        }
    }
}

impl From<common::Language> for Language {
    fn from(common_enum: common::Language) -> Self {
        match common_enum {
            common::Language::English => Language::English,
            common::Language::Spanish => Language::Spanish,
            common::Language::Portuguese => Language::Portuguese,
            // Añadir las variantes que faltan para que sea exhaustivo
            common::Language::French => Language::English, // Default a English por ahora
            common::Language::German => Language::English,
            common::Language::Italian => Language::English,
            common::Language::Russian => Language::English,
            common::Language::Chinese => Language::English,
            common::Language::Japanese => Language::English,
            common::Language::Korean => Language::English,
        }
    }
}

impl From<common::Point> for Point {
    fn from(common_point: common::Point) -> Self {
        Point {
            x: common_point.x,
            y: common_point.y,
        }
    }
} 