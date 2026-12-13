use crate::models::{AllocationDecision, MediaNode, NodeHealthStatus};
use async_trait::async_trait;
use roomly_common::{AppError, AppResult};
use roomly_room::RoomMode;
use sqlx::{PgPool, Row};
use std::collections::HashMap;
use tokio::sync::RwLock;

#[async_trait]
pub trait SchedulerRepository: Send + Sync {
    async fn upsert_node(&self, node: MediaNode) -> AppResult<()>;
    async fn get_node(&self, node_id: &str) -> AppResult<Option<MediaNode>>;
    async fn list_nodes(&self) -> AppResult<Vec<MediaNode>>;
    async fn record_allocation(&self, decision: AllocationDecision) -> AppResult<()>;
    async fn list_allocations(&self) -> AppResult<Vec<AllocationDecision>>;
}

#[derive(Default)]
struct MemorySchedulerState {
    nodes: HashMap<String, MediaNode>,
    allocations: Vec<AllocationDecision>,
}

#[derive(Default)]
pub struct InMemorySchedulerRepo {
    state: RwLock<MemorySchedulerState>,
}

impl InMemorySchedulerRepo {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl SchedulerRepository for InMemorySchedulerRepo {
    async fn upsert_node(&self, node: MediaNode) -> AppResult<()> {
        let mut guard = self.state.write().await;
        guard.nodes.insert(node.node_id.clone(), node);
        Ok(())
    }

    async fn get_node(&self, node_id: &str) -> AppResult<Option<MediaNode>> {
        let guard = self.state.read().await;
        Ok(guard.nodes.get(node_id).cloned())
    }

    async fn list_nodes(&self) -> AppResult<Vec<MediaNode>> {
        let guard = self.state.read().await;
        let mut list: Vec<_> = guard.nodes.values().cloned().collect();
        list.sort_by(|a, b| a.node_id.cmp(&b.node_id));
        Ok(list)
    }

    async fn record_allocation(&self, decision: AllocationDecision) -> AppResult<()> {
        let mut guard = self.state.write().await;
        guard.allocations.push(decision);
        Ok(())
    }

    async fn list_allocations(&self) -> AppResult<Vec<AllocationDecision>> {
        let guard = self.state.read().await;
        Ok(guard.allocations.clone())
    }
}

pub struct PgSchedulerRepo {
    pool: PgPool,
}

impl PgSchedulerRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn map_sqlx(err: sqlx::Error) -> AppError {
    AppError::Internal(format!("scheduler database error: {err}"))
}

fn row_to_node(r: &sqlx::postgres::PgRow) -> AppResult<MediaNode> {
    let status_str: &str = r.get("health_status");
    Ok(MediaNode {
        node_id: r.get("node_id"),
        region: r.get("region"),
        ws_url: r.get("ws_url"),
        api_url: r.get("api_url"),
        nic_capacity_bps: r.get("nic_capacity_bps"),
        memory_total_bytes: r.get("memory_total_bytes"),
        cpu_cores: r.get("cpu_cores"),
        cpu_utilization_pct: r.get("cpu_utilization_pct"),
        memory_used_bytes: r.get("memory_used_bytes"),
        network_ingress_bps: r.get("network_ingress_bps"),
        network_egress_bps: r.get("network_egress_bps"),
        active_rooms: r.get("active_rooms"),
        active_participants: r.get("active_participants"),
        published_tracks: r.get("published_tracks"),
        subscribed_tracks: r.get("subscribed_tracks"),
        packet_loss_pct: r.get("packet_loss_pct"),
        jitter_ms: r.get("jitter_ms"),
        media_latency_ms: r.get("media_latency_ms"),
        health_status: NodeHealthStatus::parse(status_str)
            .ok_or_else(|| AppError::Internal("invalid node health status".into()))?,
        last_heartbeat_at: r.get("last_heartbeat_at"),
        registered_at: r.get("registered_at"),
    })
}

#[async_trait]
impl SchedulerRepository for PgSchedulerRepo {
    async fn upsert_node(&self, node: MediaNode) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO scheduler.media_nodes (node_id, region, ws_url, api_url, nic_capacity_bps, memory_total_bytes, cpu_cores, cpu_utilization_pct, memory_used_bytes, network_ingress_bps, network_egress_bps, active_rooms, active_participants, published_tracks, subscribed_tracks, packet_loss_pct, jitter_ms, media_latency_ms, health_status, last_heartbeat_at, registered_at)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21)
             ON CONFLICT (node_id) DO UPDATE SET
               region = EXCLUDED.region, ws_url = EXCLUDED.ws_url, api_url = EXCLUDED.api_url,
               nic_capacity_bps = EXCLUDED.nic_capacity_bps, memory_total_bytes = EXCLUDED.memory_total_bytes,
               cpu_cores = EXCLUDED.cpu_cores, cpu_utilization_pct = EXCLUDED.cpu_utilization_pct,
               memory_used_bytes = EXCLUDED.memory_used_bytes, network_ingress_bps = EXCLUDED.network_ingress_bps,
               network_egress_bps = EXCLUDED.network_egress_bps, active_rooms = EXCLUDED.active_rooms,
               active_participants = EXCLUDED.active_participants, published_tracks = EXCLUDED.published_tracks,
               subscribed_tracks = EXCLUDED.subscribed_tracks, packet_loss_pct = EXCLUDED.packet_loss_pct,
               jitter_ms = EXCLUDED.jitter_ms, media_latency_ms = EXCLUDED.media_latency_ms,
               health_status = EXCLUDED.health_status, last_heartbeat_at = EXCLUDED.last_heartbeat_at",
        )
        .bind(&node.node_id)
        .bind(&node.region)
        .bind(&node.ws_url)
        .bind(&node.api_url)
        .bind(node.nic_capacity_bps)
        .bind(node.memory_total_bytes)
        .bind(node.cpu_cores)
        .bind(node.cpu_utilization_pct)
        .bind(node.memory_used_bytes)
        .bind(node.network_ingress_bps)
        .bind(node.network_egress_bps)
        .bind(node.active_rooms)
        .bind(node.active_participants)
        .bind(node.published_tracks)
        .bind(node.subscribed_tracks)
        .bind(node.packet_loss_pct)
        .bind(node.jitter_ms)
        .bind(node.media_latency_ms)
        .bind(node.health_status.as_str())
        .bind(node.last_heartbeat_at)
        .bind(node.registered_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn get_node(&self, node_id: &str) -> AppResult<Option<MediaNode>> {
        let row = sqlx::query("SELECT * FROM scheduler.media_nodes WHERE node_id = $1")
            .bind(node_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx)?;
        row.as_ref().map(row_to_node).transpose()
    }

    async fn list_nodes(&self) -> AppResult<Vec<MediaNode>> {
        let rows = sqlx::query("SELECT * FROM scheduler.media_nodes ORDER BY node_id ASC")
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?;
        rows.iter().map(row_to_node).collect()
    }

    async fn record_allocation(&self, decision: AllocationDecision) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO scheduler.allocation_decisions (decision_id, room_id, node_id, mode, expected_participants, score, reason, created_at) VALUES ($1,$2,$3,$4,$5,$6,$7,$8)",
        )
        .bind(decision.decision_id)
        .bind(decision.room_id)
        .bind(&decision.node_id)
        .bind(decision.mode.as_str())
        .bind(decision.expected_participants)
        .bind(decision.score)
        .bind(&decision.reason)
        .bind(decision.created_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn list_allocations(&self) -> AppResult<Vec<AllocationDecision>> {
        let rows = sqlx::query(
            "SELECT decision_id, room_id, node_id, mode, expected_participants, score, reason, created_at FROM scheduler.allocation_decisions ORDER BY created_at DESC LIMIT 100",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        rows.into_iter()
            .map(|r| {
                let mode_str: &str = r.get("mode");
                Ok(AllocationDecision {
                    decision_id: r.get("decision_id"),
                    room_id: r.get("room_id"),
                    node_id: r.get("node_id"),
                    mode: RoomMode::parse(mode_str)
                        .ok_or_else(|| AppError::Internal("invalid room mode".into()))?,
                    expected_participants: r.get("expected_participants"),
                    score: r.get("score"),
                    reason: r.get("reason"),
                    created_at: r.get("created_at"),
                })
            })
            .collect()
    }
}
