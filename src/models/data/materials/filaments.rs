use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use crate::models::data::materials::MaterialDB;
use uuid::Uuid;
#[cfg(feature = "schema")]
use rocket_okapi::okapi::{schemars, schemars::JsonSchema};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct Filament {
    pub uid: Uuid,
    pub source_id: Uuid,
    pub source: MaterialDB,
    pub name: String,
    pub diameter_tolerance: f64,
    pub density: f64,
    pub min_print_temperature: u32,
    pub max_print_temperature: u32,
    pub min_bed_temperature: u32,
    pub max_bed_temperature: u32,
    pub discontinued: bool,
    pub brand_id: Uuid,
    pub material_id: Uuid,
    pub slug: String,
    pub material: String,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct FilamentVariant {
    pub uid: Uuid,
    pub source_id: Uuid,
    pub source: MaterialDB,
    pub name: String,
    pub color_hex: String,
    pub discontinued: bool,
    pub filament_id: Uuid,
    pub slug: String,
    pub traits: Option<HashMap<String, bool>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct FilamentSize {
    pub uid: Uuid,
    pub source_id: Uuid,
    pub source: MaterialDB,
    pub filament_weight: f64,
    pub diameter: f64,
    pub spool_refill: bool,
    pub empty_spool_weight: bool,
    pub spool_core_diameter: f64,
    pub article_number: String,
    pub discontinued: bool,
    pub id: Uuid,
    pub variant_id: Uuid,
}


#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[cfg_attr(feature = "fromform", derive(FromForm))]
pub struct CreateFilament {
    pub source_id: Uuid,
    pub source: Option<MaterialDB>,
    pub name: String,
    pub diameter_tolerance: f64,
    pub density: f64,
    pub min_print_temperature: u32,
    pub max_print_temperature: u32,
    pub min_bed_temperature: u32,
    pub max_bed_temperature: u32,
    pub discontinued: bool,
    pub brand_id: Uuid,
    pub material_id: Uuid,
    pub slug: String,
    pub material: String,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[cfg_attr(feature = "fromform", derive(FromForm))]
pub struct CreateFilamentVariant {
    pub source_id: Uuid,
    pub source: Option<MaterialDB>,
    pub name: String,
    pub color_hex: String,
    pub discontinued: bool,
    pub filament_id: Uuid,
    pub slug: String,
    pub traits: Option<HashMap<String, bool>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[cfg_attr(feature = "fromform", derive(FromForm))]
pub struct CreateFilamentSize {
    pub source_id: Uuid,
    pub source: Option<MaterialDB>,
    pub filament_weight: f64,
    pub diameter: f64,
    pub spool_refill: bool,
    pub empty_spool_weight: bool,
    pub spool_core_diameter: f64,
    pub article_number: String,
    pub discontinued: bool,
    pub id: Uuid,
    pub variant_id: Uuid,
}
