use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Prodi {
    pub id: i64,
    pub ptn_id: i64,
    pub nama: String,
    pub jenjang: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Rujukan {
    pub jalur: String,
    pub tahun: i64,
    pub sumber: String,
    pub catatan: Option<String>,
    pub metrik: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProdiDenganRujukan {
    pub id: i64,
    pub ptn_id: i64,
    pub nama: String,
    pub jenjang: String,
    pub rujukan: Vec<Rujukan>,
}
