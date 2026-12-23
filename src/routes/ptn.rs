use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};

use crate::{
    app::AppState,
    error::AppError,
    models::{prodi::ProdiDenganRujukan, ptn::Ptn},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/ptn", get(list_ptn))
        .route("/ptn/{id}/prodi", get(list_prodi_by_ptn))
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

/// Daftar prodi pada PTN (termasuk rujukan terbaru)
#[utoipa::path(
    get,
    path = "/ptn/{id}/prodi",
    tag = "PTN",
    params(
        ("id" = i64, Path, description = "ID PTN")
    ),
    responses(
        (status = 200, description = "Daftar prodi", body = Vec<ProdiDenganRujukan>),
        (status = 404, description = "PTN tidak ditemukan", body = crate::error::ErrorBody),
        (status = 500, description = "Internal error", body = crate::error::ErrorBody)
    )
)]
pub async fn list_prodi_by_ptn(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<ProdiDenganRujukan>>, AppError> {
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

    let rows = sqlx::query_as::<_, ProdiDenganRujukan>(
        r#"
        SELECT
            p.id,
            p.ptn_id,
            p.nama,
            p.jenjang,
            r.nilai_rujukan AS nilai_rujukan,
            r.tahun AS tahun_rujukan,
            r.sumber AS sumber_rujukan
        FROM prodi p
        LEFT JOIN rujukan r
            ON r.prodi_id = p.id
           AND r.tahun = (
                SELECT MAX(r2.tahun) FROM rujukan r2 WHERE r2.prodi_id = p.id
           )
        WHERE p.ptn_id = ?
        ORDER BY p.nama ASC
        "#,
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(rows))
}
