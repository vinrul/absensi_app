use std::sync::Arc;

use sqlx::PgPool;

use crate::config::Settings;
use crate::middleware::rate_limit::PenjagaLaju;
use crate::service::face::FaceClient;
use crate::service::push::FcmClient;
use crate::service::storage::LocalStorage;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub settings: Arc<Settings>,
    pub storage: LocalStorage,
    pub rate: Arc<PenjagaLaju>,
    pub push: Arc<FcmClient>,
    pub face: Arc<FaceClient>,
}

impl AppState {
    pub fn new(pool: PgPool, settings: Settings) -> Self {
        let storage = LocalStorage::new(settings.upload_dir.clone());
        let push = Arc::new(FcmClient::dari_settings(&settings));
        let face = Arc::new(FaceClient::dari_settings(&settings));
        Self {
            pool,
            settings: Arc::new(settings),
            storage,
            rate: Arc::new(PenjagaLaju::new()),
            push,
            face,
        }
    }
}
