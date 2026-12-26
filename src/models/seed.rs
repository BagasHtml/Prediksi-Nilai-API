use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct SeedData {
    #[serde(default)]
    pub ptn: Vec<PtnSeed>,
    #[serde(default)]
    pub prodi: Vec<ProdiSeed>,
    #[serde(default)]
    pub rujukan: Vec<RujukanSeed>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PtnSeed {
    pub id: i64,
    pub nama: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProdiSeed {
    pub id: i64,
    pub ptn_id: i64,
    pub nama: String,
    pub jenjang: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RujukanSeed {
    pub prodi_id: i64,
    pub jalur: String,
    pub tahun: i64,
    pub sumber: String,
    #[serde(default)]
    pub catatan: Option<String>,
    #[serde(default)]
    pub metrik: BTreeMap<String, f64>,
}
