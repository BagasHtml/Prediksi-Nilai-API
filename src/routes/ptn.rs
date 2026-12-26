use std::collections::{BTreeMap, HashMap};

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use serde::Deserialize;
use sqlx::FromRow;
use utoipa::IntoParams;

use crate::{
    app::AppState,
    error::AppError,
    models::{
        prodi::{Prodi, ProdiDenganRujukan, Rujukan},
        ptn::Ptn,
    },
    services::metrik::JALUR_VALID,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_ptn))
        .route("/{id}/prodi", get(list_prodi_by_ptn))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ProdiQuery {
    /// Filter jalur seleksi: `snbp` atau `snbt`
    pub jalur: Option<String>,
}

#[derive(FromRow)]
struct RujukanRow {
    id: i64,
    prodi_id: i64,
    jalur: String,
    tahun: i64,
    sumber: String,
    catatan: Option<String>,
}

#[derive(FromRow)]
struct MetrikRow {
    rujukan_id: i64,
    metrik: String,
    nilai: f64,
}

/// Daftar PTN
#[utoipa::path(
    get,
    path = "/ptn",
    tag = "PTN",
    responses(
        (status = 200, description = "Daftar PTN", body = Vec<Ptn>),
        (status = 500, description = "Internal error", body = crate::error::ErrorBody)
    )
)]
pub async fn list_ptn(State(state): State<AppState>) -> Result<Json<Vec<Ptn>>, AppError> {
    let rows = sqlx::query_as::<_, Ptn>("SELECT id, nama FROM ptn ORDER BY nama ASC")
        .fetch_all(&state.db)
        .await?;
    Ok(Json(rows))
}

/// Daftar prodi pada PTN (termasuk rujukan terbaru per jalur)
#[utoipa::path(
    get,
    path = "/ptn/{id}/prodi",
    tag = "PTN",
    params(
        ("id" = i64, Path, description = "ID PTN"),
        ProdiQuery
    ),
    responses(
        (status = 200, description = "Daftar prodi", body = Vec<ProdiDenganRujukan>),
        (status = 400, description = "Parameter jalur tidak valid", body = crate::error::ErrorBody),
        (status = 404, description = "PTN tidak ditemukan", body = crate::error::ErrorBody),
        (status = 500, description = "Internal error", body = crate::error::ErrorBody)
    )
)]
pub async fn list_prodi_by_ptn(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Query(query): Query<ProdiQuery>,
) -> Result<Json<Vec<ProdiDenganRujukan>>, AppError> {
    if let Some(jalur) = &query.jalur
        && !JALUR_VALID.contains(&jalur.as_str())
    {
        return Err(AppError::BadRequest(format!(
            "jalur '{jalur}' tidak dikenal (gunakan: snbp, snbt)"
        )));
    }

    let ptn_exists = sqlx::query_scalar::<_, i64>("SELECT id FROM ptn WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await?;

    if ptn_exists.is_none() {
        return Err(AppError::NotFound(format!(
            "ptn dengan id {} tidak ditemukan",
            id
        )));
    }

    let prodi_rows = sqlx::query_as::<_, Prodi>(
        "SELECT id, ptn_id, nama, jenjang FROM prodi WHERE ptn_id = ? ORDER BY nama ASC",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;

    let rujukan_rows = sqlx::query_as::<_, RujukanRow>(
        r#"
        SELECT r.id, r.prodi_id, r.jalur, r.tahun, r.sumber, r.catatan
        FROM rujukan r
        JOIN prodi p ON p.id = r.prodi_id
        WHERE p.ptn_id = ?
          AND r.tahun = (
              SELECT MAX(r2.tahun) FROM rujukan r2
              WHERE r2.prodi_id = r.prodi_id AND r2.jalur = r.jalur
          )
          AND (? IS NULL OR r.jalur = ?)
        ORDER BY r.jalur ASC
        "#,
    )
    .bind(id)
    .bind(query.jalur.as_deref())
    .bind(query.jalur.as_deref())
    .fetch_all(&state.db)
    .await?;

    let metrik_rows = sqlx::query_as::<_, MetrikRow>(
        r#"
        SELECT rm.rujukan_id, rm.metrik, rm.nilai
        FROM rujukan_metrik rm
        JOIN rujukan r ON r.id = rm.rujukan_id
        JOIN prodi p ON p.id = r.prodi_id
        WHERE p.ptn_id = ?
          AND r.tahun = (
              SELECT MAX(r2.tahun) FROM rujukan r2
              WHERE r2.prodi_id = r.prodi_id AND r2.jalur = r.jalur
          )
          AND (? IS NULL OR r.jalur = ?)
        "#,
    )
    .bind(id)
    .bind(query.jalur.as_deref())
    .bind(query.jalur.as_deref())
    .fetch_all(&state.db)
    .await?;

    let mut metrik_per_rujukan: HashMap<i64, BTreeMap<String, f64>> = HashMap::new();
    for m in metrik_rows {
        metrik_per_rujukan
            .entry(m.rujukan_id)
            .or_default()
            .insert(m.metrik, m.nilai);
    }

    let mut rujukan_per_prodi: HashMap<i64, Vec<Rujukan>> = HashMap::new();
    for r in rujukan_rows {
        rujukan_per_prodi
            .entry(r.prodi_id)
            .or_default()
            .push(Rujukan {
                jalur: r.jalur,
                tahun: r.tahun,
                sumber: r.sumber,
                catatan: r.catatan,
                metrik: metrik_per_rujukan.remove(&r.id).unwrap_or_default(),
            });
    }

    let result = prodi_rows
        .into_iter()
        .map(|p| ProdiDenganRujukan {
            rujukan: rujukan_per_prodi.remove(&p.id).unwrap_or_default(),
            id: p.id,
            ptn_id: p.ptn_id,
            nama: p.nama,
            jenjang: p.jenjang,
        })
        .collect();

    Ok(Json(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    use crate::db;

    async fn app_dengan_data() -> Router {
        let pool = db::init_pool("sqlite::memory:").await.unwrap();
        db::run_migrations(&pool).await.unwrap();
        sqlx::query("INSERT INTO ptn (id, nama) VALUES (1, 'PTN A')")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO prodi (id, ptn_id, nama, jenjang) VALUES (10, 1, 'Informatika', 'S1')",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO rujukan (id, prodi_id, jalur, tahun, sumber, catatan)
             VALUES (1, 10, 'snbp', 2025, 's1', NULL),
                    (2, 10, 'snbp', 2026, 's2', 'catatan'),
                    (3, 10, 'snbt', 2026, 's3', NULL)",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO rujukan_metrik (rujukan_id, metrik, nilai)
             VALUES (1, 'rata_rata_rapor', 80.0),
                    (2, 'rata_rata_rapor', 85.0),
                    (3, 'skor_total', 700.0)",
        )
        .execute(&pool)
        .await
        .unwrap();

        router().with_state(AppState { db: pool })
    }

    #[tokio::test]
    async fn prodi_menampilkan_rujukan_terbaru_per_jalur_dan_filter() {
        let app = app_dengan_data().await;
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/1/prodi?jalur=snbt")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let rujukan = &json[0]["rujukan"];
        assert_eq!(rujukan.as_array().unwrap().len(), 1);
        assert_eq!(rujukan[0]["jalur"], "snbt");
        assert_eq!(rujukan[0]["metrik"]["skor_total"], 700.0);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/1/prodi")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let rujukan = json[0]["rujukan"].as_array().unwrap();
        assert_eq!(rujukan.len(), 2);
        assert_eq!(rujukan[0]["tahun"], 2026);
        assert_eq!(rujukan[0]["metrik"]["rata_rata_rapor"], 85.0);
    }

    #[tokio::test]
    async fn jalur_tidak_valid_ditolak() {
        let app = app_dengan_data().await;
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/1/prodi?jalur=mandiri")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    }
}
