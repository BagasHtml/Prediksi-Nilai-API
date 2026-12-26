use std::{collections::HashSet, fs, path::Path};

use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};

use crate::{
    error::AppError,
    models::seed::SeedData,
    services::metrik::{JALUR_VALID, rentang_metrik},
};

pub type DbPool = SqlitePool;

pub async fn init_pool(database_url: &str) -> Result<DbPool, AppError> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    sqlx::query("PRAGMA foreign_keys = ON;")
        .execute(&pool)
        .await?;

    Ok(pool)
}

pub async fn run_migrations(pool: &DbPool) -> Result<(), AppError> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS ptn (
            id INTEGER PRIMARY KEY,
            nama TEXT NOT NULL UNIQUE
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS prodi (
            id INTEGER PRIMARY KEY,
            ptn_id INTEGER NOT NULL,
            nama TEXT NOT NULL,
            jenjang TEXT NOT NULL,
            FOREIGN KEY (ptn_id) REFERENCES ptn(id) ON DELETE CASCADE,
            UNIQUE (ptn_id, nama, jenjang)
        );
        "#,
    )
    .execute(pool)
    .await?;

    // Skema lama satu nilai per prodi/tahun; rujukan selalu dimuat ulang dari seed.json.
    let skema_lama: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pragma_table_info('rujukan') WHERE name = 'nilai_rujukan'",
    )
    .fetch_one(pool)
    .await?;
    if skema_lama > 0 {
        sqlx::query("DROP TABLE IF EXISTS rujukan_metrik")
            .execute(pool)
            .await?;
        sqlx::query("DROP TABLE IF EXISTS rujukan")
            .execute(pool)
            .await?;
    }

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS rujukan (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            prodi_id INTEGER NOT NULL,
            jalur TEXT NOT NULL CHECK (jalur IN ('snbp', 'snbt')),
            tahun INTEGER NOT NULL,
            sumber TEXT NOT NULL,
            catatan TEXT,
            FOREIGN KEY (prodi_id) REFERENCES prodi(id) ON DELETE CASCADE,
            UNIQUE (prodi_id, jalur, tahun)
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS rujukan_metrik (
            rujukan_id INTEGER NOT NULL,
            metrik TEXT NOT NULL,
            nilai REAL NOT NULL,
            PRIMARY KEY (rujukan_id, metrik),
            FOREIGN KEY (rujukan_id) REFERENCES rujukan(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn load_seed(pool: &DbPool, seed_path: &str) -> Result<(), AppError> {
    let path = Path::new(seed_path);
    if !path.exists() {
        tracing::warn!("file seed tidak ditemukan: {} (dilewati)", seed_path);
        return Ok(());
    }

    let content = fs::read_to_string(path)?;
    let seed: SeedData = serde_json::from_str(&content)
        .map_err(|e| AppError::BadRequest(format!("format seed.json tidak valid: {e}")))?;

    validate_seed(&seed)?;

    let mut tx = pool.begin().await?;

    for ptn in &seed.ptn {
        sqlx::query(
            r#"
            INSERT INTO ptn (id, nama)
            VALUES (?, ?)
            ON CONFLICT(id) DO UPDATE SET nama = excluded.nama
            "#,
        )
        .bind(ptn.id)
        .bind(ptn.nama.trim())
        .execute(&mut *tx)
        .await?;
    }

    for prodi in &seed.prodi {
        sqlx::query(
            r#"
            INSERT INTO prodi (id, ptn_id, nama, jenjang)
            VALUES (?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                ptn_id = excluded.ptn_id,
                nama = excluded.nama,
                jenjang = excluded.jenjang
            "#,
        )
        .bind(prodi.id)
        .bind(prodi.ptn_id)
        .bind(prodi.nama.trim())
        .bind(prodi.jenjang.trim())
        .execute(&mut *tx)
        .await?;
    }

    for r in &seed.rujukan {
        let catatan = r
            .catatan
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let rujukan_id: i64 = sqlx::query_scalar(
            r#"
            INSERT INTO rujukan (prodi_id, jalur, tahun, sumber, catatan)
            VALUES (?, ?, ?, ?, ?)
            ON CONFLICT(prodi_id, jalur, tahun) DO UPDATE SET
                sumber = excluded.sumber,
                catatan = excluded.catatan
            RETURNING id
            "#,
        )
        .bind(r.prodi_id)
        .bind(&r.jalur)
        .bind(r.tahun)
        .bind(r.sumber.trim())
        .bind(catatan)
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query("DELETE FROM rujukan_metrik WHERE rujukan_id = ?")
            .bind(rujukan_id)
            .execute(&mut *tx)
            .await?;
        for (metrik, nilai) in &r.metrik {
            sqlx::query("INSERT INTO rujukan_metrik (rujukan_id, metrik, nilai) VALUES (?, ?, ?)")
                .bind(rujukan_id)
                .bind(metrik)
                .bind(nilai)
                .execute(&mut *tx)
                .await?;
        }
    }

    tx.commit().await?;
    tracing::info!(
        "seed dimuat: {} ptn, {} prodi, {} rujukan",
        seed.ptn.len(),
        seed.prodi.len(),
        seed.rujukan.len()
    );

    Ok(())
}

fn validate_seed(seed: &SeedData) -> Result<(), AppError> {
    let mut ptn_ids = HashSet::new();
    let mut ptn_nama = HashSet::new();
    for ptn in &seed.ptn {
        if !ptn_ids.insert(ptn.id) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: ptn id {} muncul lebih dari sekali",
                ptn.id
            )));
        }
        let nama_key = ptn.nama.trim().to_lowercase();
        if nama_key.is_empty() {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: nama ptn id {} kosong",
                ptn.id
            )));
        }
        if !ptn_nama.insert(nama_key.clone()) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: nama ptn '{}' muncul lebih dari sekali",
                ptn.nama
            )));
        }
    }

    let mut prodi_ids = HashSet::new();
    let mut prodi_keys = HashSet::new();
    for prodi in &seed.prodi {
        if !prodi_ids.insert(prodi.id) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: prodi id {} muncul lebih dari sekali",
                prodi.id
            )));
        }
        if !ptn_ids.contains(&prodi.ptn_id) {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: prodi id {} mengacu ke ptn_id {} yang tidak ada",
                prodi.id, prodi.ptn_id
            )));
        }
        let nama = prodi.nama.trim();
        let jenjang = prodi.jenjang.trim();
        if nama.is_empty() || jenjang.is_empty() {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: prodi id {} memiliki nama/jenjang kosong",
                prodi.id
            )));
        }
        let key = (prodi.ptn_id, nama.to_lowercase(), jenjang.to_lowercase());
        if !prodi_keys.insert(key) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: prodi '{}' ({}) pada ptn_id {} muncul lebih dari sekali",
                prodi.nama, prodi.jenjang, prodi.ptn_id
            )));
        }
    }

    let mut rujukan_keys = HashSet::new();
    for r in &seed.rujukan {
        if !prodi_ids.contains(&r.prodi_id) {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: rujukan mengacu ke prodi_id {} yang tidak ada",
                r.prodi_id
            )));
        }
        if !JALUR_VALID.contains(&r.jalur.as_str()) {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: jalur '{}' untuk prodi_id {} tidak dikenal",
                r.jalur, r.prodi_id
            )));
        }
        if r.tahun < 2000 {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: tahun rujukan prodi_id {} tidak valid",
                r.prodi_id
            )));
        }
        if r.sumber.trim().is_empty() {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: sumber rujukan prodi_id {} kosong",
                r.prodi_id
            )));
        }
        if r.metrik.is_empty() {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: metrik rujukan prodi_id {} jalur {} tahun {} kosong",
                r.prodi_id, r.jalur, r.tahun
            )));
        }
        for (metrik, nilai) in &r.metrik {
            let Some((min, max)) = rentang_metrik(&r.jalur, r.tahun, metrik) else {
                return Err(AppError::BadRequest(format!(
                    "seed tidak valid: metrik '{}' tidak dikenal untuk jalur {} tahun {} (prodi_id {})",
                    metrik, r.jalur, r.tahun, r.prodi_id
                )));
            };
            if !nilai.is_finite() || *nilai < min || *nilai > max {
                return Err(AppError::BadRequest(format!(
                    "seed tidak valid: metrik '{}' prodi_id {} harus {}-{}",
                    metrik, r.prodi_id, min, max
                )));
            }
        }
        let key = (r.prodi_id, r.jalur.clone(), r.tahun);
        if !rujukan_keys.insert(key) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: rujukan prodi_id {} jalur {} tahun {} muncul lebih dari sekali",
                r.prodi_id, r.jalur, r.tahun
            )));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn setup_pool() -> DbPool {
        let pool = init_pool("sqlite::memory:").await.unwrap();
        run_migrations(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn migrations_and_empty_seed_work() {
        let pool = setup_pool().await;
        let seed = SeedData {
            ptn: vec![],
            prodi: vec![],
            rujukan: vec![],
        };
        validate_seed(&seed).unwrap();
        load_seed(&pool, "data/does-not-exist.json").await.unwrap();
    }

    #[tokio::test]
    async fn duplicate_ptn_id_rejected() {
        let seed = SeedData {
            ptn: vec![
                crate::models::seed::PtnSeed {
                    id: 1,
                    nama: "A".into(),
                },
                crate::models::seed::PtnSeed {
                    id: 1,
                    nama: "B".into(),
                },
            ],
            prodi: vec![],
            rujukan: vec![],
        };
        let err = validate_seed(&seed).unwrap_err();
        assert!(err.to_string().contains("duplikat"));
    }

    fn seed_dengan_rujukan(rujukan: Vec<crate::models::seed::RujukanSeed>) -> SeedData {
        SeedData {
            ptn: vec![crate::models::seed::PtnSeed {
                id: 1,
                nama: "PTN A".into(),
            }],
            prodi: vec![crate::models::seed::ProdiSeed {
                id: 10,
                ptn_id: 1,
                nama: "Informatika".into(),
                jenjang: "S1".into(),
            }],
            rujukan,
        }
    }

    fn rujukan(
        jalur: &str,
        tahun: i64,
        metrik: &[(&str, f64)],
    ) -> crate::models::seed::RujukanSeed {
        crate::models::seed::RujukanSeed {
            prodi_id: 10,
            jalur: jalur.into(),
            tahun,
            sumber: "s1".into(),
            catatan: None,
            metrik: metrik.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        }
    }

    #[tokio::test]
    async fn duplicate_rujukan_per_prodi_jalur_tahun_rejected() {
        let seed = seed_dengan_rujukan(vec![
            rujukan("snbp", 2025, &[("rata_rata_rapor", 80.0)]),
            rujukan("snbp", 2025, &[("rata_rata_rapor", 82.0)]),
        ]);
        let err = validate_seed(&seed).unwrap_err();
        assert!(err.to_string().contains("duplikat"));
    }

    #[tokio::test]
    async fn jalur_sama_beda_tahun_atau_jalur_boleh() {
        let seed = seed_dengan_rujukan(vec![
            rujukan("snbp", 2025, &[("rata_rata_rapor", 80.0)]),
            rujukan("snbp", 2026, &[("rata_rata_rapor", 82.0)]),
            rujukan("snbt", 2026, &[("skor_total", 700.0)]),
        ]);
        validate_seed(&seed).unwrap();
    }

    #[tokio::test]
    async fn metrik_harus_sesuai_jalur_dan_tahun() {
        let salah_tahun = seed_dengan_rujukan(vec![rujukan(
            "snbt",
            2027,
            &[("literasi_bahasa_indonesia", 600.0)],
        )]);
        assert!(validate_seed(&salah_tahun).is_err());

        let baru = seed_dengan_rujukan(vec![rujukan(
            "snbt",
            2027,
            &[("literasi_ilmu_pengetahuan", 600.0)],
        )]);
        validate_seed(&baru).unwrap();

        let salah_jalur =
            seed_dengan_rujukan(vec![rujukan("snbp", 2026, &[("skor_total", 700.0)])]);
        assert!(validate_seed(&salah_jalur).is_err());

        let jalur_asing =
            seed_dengan_rujukan(vec![rujukan("mandiri", 2026, &[("skor_total", 70.0)])]);
        assert!(validate_seed(&jalur_asing).is_err());
    }

    #[tokio::test]
    async fn nilai_metrik_di_luar_rentang_ditolak() {
        let rapor_lebih =
            seed_dengan_rujukan(vec![rujukan("snbp", 2026, &[("rata_rata_rapor", 101.0)])]);
        assert!(validate_seed(&rapor_lebih).is_err());

        let utbk_negatif =
            seed_dengan_rujukan(vec![rujukan("snbt", 2026, &[("skor_total", -1.0)])]);
        assert!(validate_seed(&utbk_negatif).is_err());
    }

    #[tokio::test]
    async fn db_unique_constraint_rejects_duplicate() {
        let pool = setup_pool().await;
        sqlx::query("INSERT INTO ptn (id, nama) VALUES (1, 'PTN A')")
            .execute(&pool)
            .await
            .unwrap();
        let res = sqlx::query("INSERT INTO ptn (id, nama) VALUES (1, 'PTN B')")
            .execute(&pool)
            .await;
        assert!(res.is_err());
    }
}
