pub const JALUR_VALID: [&str; 2] = ["snbp", "snbt"];

const SNBP_METRIK: [&str; 1] = ["rata_rata_rapor"];

const SNBT_METRIK_UMUM: [&str; 7] = [
    "skor_total",
    "pu",
    "ppu",
    "pbm",
    "pk",
    "literasi_bahasa_inggris",
    "penalaran_matematika",
];

/// Rentang valid (min, maks) untuk sebuah metrik pada jalur & tahun tertentu.
/// SNPMB tidak menerbitkan rentang skor resmi, 0-1200 hanya batas sanity check.
pub fn rentang_metrik(jalur: &str, tahun: i64, metrik: &str) -> Option<(f64, f64)> {
    match jalur {
        "snbp" if SNBP_METRIK.contains(&metrik) => Some((0.0, 100.0)),
        "snbt" => {
            let literasi = if tahun >= 2027 {
                "literasi_ilmu_pengetahuan"
            } else {
                "literasi_bahasa_indonesia"
            };
            if SNBT_METRIK_UMUM.contains(&metrik) || metrik == literasi {
                Some((0.0, 1200.0))
            } else {
                None
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snbt_literasi_berganti_mulai_2027() {
        assert!(rentang_metrik("snbt", 2026, "literasi_bahasa_indonesia").is_some());
        assert!(rentang_metrik("snbt", 2026, "literasi_ilmu_pengetahuan").is_none());
        assert!(rentang_metrik("snbt", 2027, "literasi_ilmu_pengetahuan").is_some());
        assert!(rentang_metrik("snbt", 2027, "literasi_bahasa_indonesia").is_none());
    }

    #[test]
    fn metrik_tidak_dikenal_ditolak() {
        assert!(rentang_metrik("snbp", 2026, "skor_total").is_none());
        assert!(rentang_metrik("snbt", 2026, "rata_rata_rapor").is_none());
        assert!(rentang_metrik("mandiri", 2026, "skor_total").is_none());
    }
}
