use std::sync::Arc;

use axum::Router;
use tower_governor::{GovernorLayer, governor::GovernorConfigBuilder};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{config::Config, db::DbPool, routes};

#[derive(Clone)]
pub struct AppState {
    pub db: DbPool,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        routes::health::health,
        routes::ptn::list_ptn,
        routes::ptn::list_prodi_by_ptn,
    ),
    components(schemas(
        routes::health::HealthResponse,
        crate::models::ptn::Ptn,
        crate::models::prodi::Prodi,
        crate::models::prodi::Rujukan,
        crate::models::prodi::ProdiDenganRujukan,
        crate::error::ErrorBody,
        crate::error::ErrorDetail,
    )),
    tags(
        (name = "Health", description = "Health check"),
        (name = "PTN", description = "Data PTN dan prodi")
    ),
    info(
        title = "PTN REST API",
        version = "0.1.0",
        description = "API estimasi peluang masuk PTN berbasis data rujukan historis. Hasil bersifat estimasi, bukan hasil resmi seleksi."
    )
)]
pub struct ApiDoc;

pub fn create_router(config: &Config, db: DbPool) -> Router {
    let governor_conf = Arc::new(
        GovernorConfigBuilder::default()
            .per_second(config.rate_limit_per_second)
            .burst_size(config.rate_limit_burst)
            .finish()
            .expect("konfigurasi rate limit harus valid"),
    );

    let state = AppState { db };

    let api = Router::new()
        .merge(routes::health::router())
        .merge(routes::ptn::router());

    Router::new()
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .nest("/ptn", api)
        .layer(GovernorLayer::new(governor_conf))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state)
}
