mod app;
mod config;
mod db;
mod error;
mod models;
mod routes;
mod services;

use std::net::SocketAddr;

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::Config;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ptn_rest_api=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
    let addr = config.bind_addr();

    let db = db::init_pool(&config.database_url)
        .await
        .expect("gagal koneksi database");
    db::run_migrations(&db)
        .await
        .expect("gagal menjalankan migrasi database");
    db::load_seed(&db, "data/seed.json")
        .await
        .expect("gagal memuat seed data");

    let app = app::create_router(&config, db);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("gagal bind address");

    tracing::info!("server berjalan di http://{}", addr);
    tracing::info!("swagger docs di http://{}/docs", addr);

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("server error");
}
