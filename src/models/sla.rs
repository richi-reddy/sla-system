use serde::{
    Serialize,
    Deserialize,
};

#[derive(
    Serialize,
    Deserialize,
    Debug,
    Clone
)]
pub struct Sla {
    pub name: String,
}