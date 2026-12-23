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

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct ProdiDenganRujukan {
    pub id: i64,
    pub ptn_id: i64,
    pub nama: String,
    pub jenjang: String,
    pub nilai_rujukan: Option<f64>,
    pub tahun_rujukan: Option<i64>,
    pub sumber_rujukan: Option<String>,
}
