use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[cfg(feature = "fromform")]
use rocket::FromForm;

#[cfg(feature = "schema")]
use rocket_okapi::okapi::{schemars, schemars::JsonSchema};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct Average {
    pub mean: f64,
    pub median: f64,
    pub mode: f64,
    pub standard_deviation: f64,
    pub bias: f64,
    pub count: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct FailureType {
    pub uid: Uuid,
    pub description: String,
    pub name: String,

    /// Time to failure in seconds, if available.
    pub avg_time_to_failure: Option<Average>,

    /// Print progress at the time of failure, if available.
    pub avg_print_progress_at_failure: Option<Average>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct MaterialFailureRate {
    pub material_id: Uuid,
    pub material_type_id: Uuid,
    pub failure_rate: f64,
    pub failure_types: Vec<FailureType>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct DeviceFailureRate {
    pub device_id: Uuid,
    pub device_model_id: Uuid,
    pub failure_rate: f64,
    pub failure_types: Vec<FailureType>,
}
