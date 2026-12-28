use std::time::Duration;

use kinerja_api::config::Settings;
use kinerja_api::router;
use kinerja_api::state::AppState;
use kinerja_api::telemetry;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    telemetry::init();

    let settings = Settings::from_env().map_err(|err| {
        tracing::error!("konfigurasi tidak valid: {err}");
        err
    })?;

    std::fs::create_dir_all(&settings.upload_dir)?;

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(10))
        .connect(&settings.database_url)
        .await?;

    if settings.run_migrations {
        sqlx::migrate!("./migrations").run(&pool).await?;
        tracing::info!("migrasi database selesai");
    }

    let addr = format!("{}:{}", settings.host, settings.port);
    let listener = TcpListener::bind(&addr).await?;
    tracing::info!("API berjalan di http://{addr}");

    let state = AppState::new(pool, settings);
    kinerja_api::service::mutasi::mulai_scheduler(state.clone());
    if state.settings.robot_enabled {
        kinerja_api::service::robot::mulai_scheduler(state.clone());
        tracing::info!(
            interval_detik = state.settings.robot_interval_detik,
            "penjadwal robot absensi berjalan"
        );
    }
    if state.settings.push_enabled {
        if state.push.siap() {
            kinerja_api::service::push::mulai_scheduler(state.clone());
            tracing::info!(
                interval_detik = state.settings.push_interval_detik,
                dry_run = state.settings.push_dry_run,
                "penjadwal pengingat FCM berjalan"
            );
        } else {
            tracing::warn!(
                "APP__PUSH_ENABLED=true tetapi konfigurasi FCM belum lengkap; penjadwal tidak dijalankan"
            );
        }
    }

    let app = router::build(state);
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("menerima sinyal berhenti, menutup server");
}
