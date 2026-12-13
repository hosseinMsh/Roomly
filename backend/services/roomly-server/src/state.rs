use roomly_chat::{
    ChatAppService, ChatBus, ChatRepository, InMemoryChatBus, InMemoryChatRepo, NatsChatBus,
    PgChatRepo,
};
use roomly_common::{AppConfig, auth::RateLimiter, metrics::MetricsRegistry};
use roomly_identity::{
    IdentityAppService, IdentityRepository, InMemoryIdentityRepo, PgIdentityRepo,
};
use roomly_media_control::{
    HttpLiveKitClient, LiveKitClient, MediaControlService, MockLiveKitClient,
};
use roomly_room::{InMemoryRoomRepo, PgRoomRepo, RoomAppService, RoomRepository};
use roomly_scheduler::{
    InMemorySchedulerRepo, PgSchedulerRepo, RegisterNodeInput, SchedulerAppService,
    SchedulerRepository,
};
use roomly_storage::{InMemoryStorageRepo, PgStorageRepo, StorageAppService, StorageRepository};
use sqlx::PgPool;
use std::sync::{Arc, atomic::AtomicBool};

pub struct AppState {
    pub config: AppConfig,
    pub pg_pool: Option<PgPool>,
    pub identity: Arc<IdentityAppService>,
    pub room: Arc<RoomAppService>,
    pub scheduler: Arc<SchedulerAppService>,
    pub media_control: Arc<MediaControlService>,
    pub chat: Arc<ChatAppService>,
    pub storage: Arc<StorageAppService>,
    pub rate_limiter: Arc<RateLimiter>,
    pub metrics: Arc<MetricsRegistry>,
    pub shutting_down: Arc<AtomicBool>,
}

impl AppState {
    /// Build self-contained in-memory state for unit/integration tests and zero-infra local runs.
    pub fn in_memory(config: AppConfig) -> Arc<Self> {
        let identity_repo: Arc<dyn IdentityRepository> = Arc::new(InMemoryIdentityRepo::new());
        let room_repo: Arc<dyn RoomRepository> = Arc::new(InMemoryRoomRepo::new());
        let scheduler_repo: Arc<dyn SchedulerRepository> = Arc::new(InMemorySchedulerRepo::new());
        let chat_repo: Arc<dyn ChatRepository> = Arc::new(InMemoryChatRepo::new());
        let chat_bus: Arc<dyn ChatBus> = Arc::new(InMemoryChatBus::new());
        let storage_repo: Arc<dyn StorageRepository> = Arc::new(InMemoryStorageRepo::new());
        let lk_client: Arc<dyn LiveKitClient> = Arc::new(MockLiveKitClient::default());

        Arc::new(Self {
            identity: Arc::new(IdentityAppService::new(identity_repo, config.clone())),
            room: Arc::new(RoomAppService::new(room_repo)),
            scheduler: Arc::new(SchedulerAppService::new(scheduler_repo, config.clone())),
            media_control: Arc::new(MediaControlService::new(lk_client, config.clone())),
            chat: Arc::new(ChatAppService::new(chat_repo, chat_bus)),
            storage: Arc::new(StorageAppService::new(storage_repo, config.clone())),
            rate_limiter: Arc::new(RateLimiter::new()),
            metrics: Arc::new(MetricsRegistry::default()),
            shutting_down: Arc::new(AtomicBool::new(false)),
            pg_pool: None,
            config,
        })
    }

    /// Build production/compose state backed by PostgreSQL, NATS JetStream, and LiveKit HTTP APIs.
    pub async fn from_config(config: AppConfig) -> Result<Arc<Self>, String> {
        let pg_pool = match &config.database_url {
            Some(url) => {
                let pool = PgPool::connect(url)
                    .await
                    .map_err(|e| format!("postgres connect failed: {e}"))?;
                Some(pool)
            }
            None => None,
        };

        struct RepoBundle {
            identity: Arc<dyn IdentityRepository>,
            room: Arc<dyn RoomRepository>,
            scheduler: Arc<dyn SchedulerRepository>,
            chat: Arc<dyn ChatRepository>,
            storage: Arc<dyn StorageRepository>,
        }

        let repos = match &pg_pool {
            Some(pool) => RepoBundle {
                identity: Arc::new(PgIdentityRepo::new(pool.clone())),
                room: Arc::new(PgRoomRepo::new(pool.clone())),
                scheduler: Arc::new(PgSchedulerRepo::new(pool.clone())),
                chat: Arc::new(PgChatRepo::new(pool.clone())),
                storage: Arc::new(PgStorageRepo::new(pool.clone())),
            },
            None => RepoBundle {
                identity: Arc::new(InMemoryIdentityRepo::new()),
                room: Arc::new(InMemoryRoomRepo::new()),
                scheduler: Arc::new(InMemorySchedulerRepo::new()),
                chat: Arc::new(InMemoryChatRepo::new()),
                storage: Arc::new(InMemoryStorageRepo::new()),
            },
        };
        let (identity_repo, room_repo, scheduler_repo, chat_repo, storage_repo) = (
            repos.identity,
            repos.room,
            repos.scheduler,
            repos.chat,
            repos.storage,
        );

        let chat_bus: Arc<dyn ChatBus> = match &config.nats_url {
            Some(url) => match async_nats::connect(url).await {
                Ok(client) => Arc::new(NatsChatBus::new(client)),
                Err(e) => {
                    tracing::warn!(error = %e, "NATS unavailable; falling back to in-memory chat bus");
                    Arc::new(InMemoryChatBus::new())
                }
            },
            None => Arc::new(InMemoryChatBus::new()),
        };

        let lk_client: Arc<dyn LiveKitClient> = if config.env == "development" && pg_pool.is_none()
        {
            Arc::new(MockLiveKitClient::default())
        } else {
            Arc::new(HttpLiveKitClient::new(
                config.livekit_api_key.clone(),
                config.livekit_api_secret.clone(),
            ))
        };

        let scheduler = Arc::new(SchedulerAppService::new(scheduler_repo, config.clone()));
        if config.env == "development" && pg_pool.is_none() {
            let _ = scheduler
                .register_node(RegisterNodeInput {
                    node_id: "media-local-1".to_string(),
                    region: "local".to_string(),
                    ws_url: config.livekit_ws_url.clone(),
                    api_url: config.livekit_http_url.clone(),
                    nic_capacity_bps: 10_000_000_000,
                    memory_total_bytes: 16_000_000_000,
                    cpu_cores: 8,
                })
                .await;
        }

        Ok(Arc::new(Self {
            identity: Arc::new(IdentityAppService::new(identity_repo, config.clone())),
            room: Arc::new(RoomAppService::new(room_repo)),
            scheduler,
            media_control: Arc::new(MediaControlService::new(lk_client, config.clone())),
            chat: Arc::new(ChatAppService::new(chat_repo, chat_bus)),
            storage: Arc::new(StorageAppService::new(storage_repo, config.clone())),
            rate_limiter: Arc::new(RateLimiter::new()),
            metrics: Arc::new(MetricsRegistry::default()),
            shutting_down: Arc::new(AtomicBool::new(false)),
            pg_pool,
            config,
        }))
    }
}
