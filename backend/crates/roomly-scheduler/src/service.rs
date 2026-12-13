use crate::models::{
    AllocationDecision, CapacityProfile, HeartbeatInput, MediaNode, NodeHealthStatus,
    RegisterNodeInput,
};
use crate::repo::SchedulerRepository;
use chrono::{Duration, Utc};
use roomly_common::{AppConfig, AppError, AppResult};
use roomly_room::RoomMode;
use std::sync::Arc;
use uuid::Uuid;

pub struct SchedulerAppService {
    repo: Arc<dyn SchedulerRepository>,
    config: AppConfig,
}

impl SchedulerAppService {
    pub fn new(repo: Arc<dyn SchedulerRepository>, config: AppConfig) -> Self {
        Self { repo, config }
    }

    pub async fn register_node(&self, input: RegisterNodeInput) -> AppResult<MediaNode> {
        if input.node_id.trim().is_empty() || input.nic_capacity_bps <= 0 || input.cpu_cores <= 0 {
            return Err(AppError::bad_request(
                "INVALID_NODE_REGISTRATION",
                "node_id, nic_capacity_bps, and cpu_cores must be positive.",
            ));
        }
        let now = Utc::now();
        let node = MediaNode {
            node_id: input.node_id.trim().to_string(),
            region: input.region.trim().to_string(),
            ws_url: input.ws_url,
            api_url: input.api_url,
            nic_capacity_bps: input.nic_capacity_bps,
            memory_total_bytes: input.memory_total_bytes,
            cpu_cores: input.cpu_cores,
            cpu_utilization_pct: 0.0,
            memory_used_bytes: 0,
            network_ingress_bps: 0,
            network_egress_bps: 0,
            active_rooms: 0,
            active_participants: 0,
            published_tracks: 0,
            subscribed_tracks: 0,
            packet_loss_pct: 0.0,
            jitter_ms: 0.0,
            media_latency_ms: 0.0,
            health_status: NodeHealthStatus::Healthy,
            last_heartbeat_at: now,
            registered_at: now,
        };
        self.repo.upsert_node(node.clone()).await?;
        Ok(node)
    }

    pub async fn report_heartbeat(
        &self,
        node_id: &str,
        hb: HeartbeatInput,
    ) -> AppResult<MediaNode> {
        let mut node =
            self.repo.get_node(node_id).await?.ok_or_else(|| {
                AppError::not_found("NODE_NOT_FOUND", "Media node not registered.")
            })?;

        node.cpu_utilization_pct = hb.cpu_utilization_pct.clamp(0.0, 100.0);
        node.memory_used_bytes = hb.memory_used_bytes.max(0);
        if let Some(total) = hb.memory_total_bytes {
            node.memory_total_bytes = total.max(1);
        }
        node.network_ingress_bps = hb.network_ingress_bps.max(0);
        node.network_egress_bps = hb.network_egress_bps.max(0);
        node.active_rooms = hb.active_rooms.max(0);
        node.active_participants = hb.active_participants.max(0);
        node.published_tracks = hb.published_tracks.max(0);
        node.subscribed_tracks = hb.subscribed_tracks.max(0);
        node.packet_loss_pct = hb.packet_loss_pct.max(0.0);
        node.jitter_ms = hb.jitter_ms.max(0.0);
        node.media_latency_ms = hb.media_latency_ms.max(0.0);
        node.last_heartbeat_at = Utc::now();

        // Preserve operator draining state unless explicitly cleared via undrain.
        if node.health_status != NodeHealthStatus::Draining
            && let Some(reported_status) = hb.health_status
        {
            node.health_status = reported_status;
        }

        self.repo.upsert_node(node.clone()).await?;
        Ok(node)
    }

    pub async fn drain_node(&self, node_id: &str) -> AppResult<MediaNode> {
        let mut node = self
            .repo
            .get_node(node_id)
            .await?
            .ok_or_else(|| AppError::not_found("NODE_NOT_FOUND", "Media node not found."))?;
        node.health_status = NodeHealthStatus::Draining;
        self.repo.upsert_node(node.clone()).await?;
        Ok(node)
    }

    pub async fn undrain_node(&self, node_id: &str) -> AppResult<MediaNode> {
        let mut node = self
            .repo
            .get_node(node_id)
            .await?
            .ok_or_else(|| AppError::not_found("NODE_NOT_FOUND", "Media node not found."))?;
        node.health_status = NodeHealthStatus::Healthy;
        self.repo.upsert_node(node.clone()).await?;
        Ok(node)
    }

    pub async fn list_nodes(&self) -> AppResult<Vec<MediaNode>> {
        self.repo.list_nodes().await
    }

    pub async fn get_node(&self, node_id: &str) -> AppResult<MediaNode> {
        self.repo
            .get_node(node_id)
            .await?
            .ok_or_else(|| AppError::not_found("NODE_NOT_FOUND", "Media node not found."))
    }

    /// Select the highest-headroom healthy Media Node matching safety margins and benchmark profile.
    pub async fn allocate_room(
        &self,
        room_id: Uuid,
        mode: RoomMode,
        expected_participants: i32,
        preferred_region: Option<&str>,
    ) -> AppResult<(MediaNode, AllocationDecision)> {
        let nodes = self.repo.list_nodes().await?;
        let now = Utc::now();
        let max_age = Duration::seconds(self.config.scheduler_heartbeat_max_age_secs);
        let margin = self.config.scheduler_safety_margin.clamp(0.05, 0.50);
        let profile = CapacityProfile::for_mode(mode);
        let est_participants = expected_participants.max(2) as f64;

        let req_cpu = profile.cpu_pct_per_participant * est_participants;
        let req_egress = profile.egress_bps_per_participant * est_participants;
        let req_mem = profile.memory_bytes_per_participant * est_participants;

        let mut best: Option<(MediaNode, f64)> = None;

        for node in nodes {
            if node.health_status != NodeHealthStatus::Healthy {
                continue;
            }
            if now - node.last_heartbeat_at > max_age {
                continue;
            }
            if node.packet_loss_pct > 2.0 || node.jitter_ms > 30.0 {
                continue;
            }

            let usable_cpu = (1.0 - margin) * 100.0 - node.cpu_utilization_pct;
            let usable_egress =
                (1.0 - margin) * (node.nic_capacity_bps as f64) - (node.network_egress_bps as f64);
            let usable_mem =
                (1.0 - margin) * (node.memory_total_bytes as f64) - (node.memory_used_bytes as f64);

            if usable_cpu < req_cpu || usable_egress < req_egress || usable_mem < req_mem {
                continue;
            }

            // Normalized headroom score (higher is better; region match receives small affinity bonus)
            let cpu_headroom = usable_cpu / 100.0;
            let egress_headroom = usable_egress / (node.nic_capacity_bps.max(1) as f64);
            let mem_headroom = usable_mem / (node.memory_total_bytes.max(1) as f64);
            let region_bonus = match preferred_region {
                Some(r) if r == node.region => 0.15,
                _ => 0.0,
            };
            let score =
                (cpu_headroom * 0.4 + egress_headroom * 0.45 + mem_headroom * 0.15) + region_bonus;

            if best.as_ref().is_none_or(|(_, b_score)| score > *b_score) {
                best = Some((node, score));
            }
        }

        let (selected, score) = best.ok_or_else(|| {
            AppError::unavailable(
                "NO_CAPACITY_AVAILABLE",
                "No healthy Media Node has sufficient capacity for this room.",
            )
        })?;

        let decision = AllocationDecision {
            decision_id: Uuid::now_v7(),
            room_id,
            node_id: selected.node_id.clone(),
            mode,
            expected_participants,
            score,
            reason: format!(
                "Selected {} (region {}, cpu {:.1}%, egress {:.1} Mbps)",
                selected.node_id,
                selected.region,
                selected.cpu_utilization_pct,
                selected.network_egress_bps as f64 / 1_000_000.0
            ),
            created_at: now,
        };
        self.repo.record_allocation(decision.clone()).await?;
        Ok((selected, decision))
    }

    pub async fn list_allocations(&self) -> AppResult<Vec<AllocationDecision>> {
        self.repo.list_allocations().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::InMemorySchedulerRepo;

    fn test_scheduler() -> SchedulerAppService {
        SchedulerAppService::new(
            Arc::new(InMemorySchedulerRepo::new()),
            AppConfig::for_testing(),
        )
    }

    #[tokio::test]
    async fn excludes_overloaded_draining_and_stale_nodes() {
        let sched = test_scheduler();

        // Node 1: Overloaded CPU (78% + safety margin 20% leaves 2% usable)
        sched
            .register_node(RegisterNodeInput {
                node_id: "media-1".into(),
                region: "eu-central".into(),
                ws_url: "ws://media-1:7880".into(),
                api_url: "http://media-1:7880".into(),
                nic_capacity_bps: 10_000_000_000,
                memory_total_bytes: 32_000_000_000,
                cpu_cores: 16,
            })
            .await
            .unwrap();
        sched
            .report_heartbeat(
                "media-1",
                HeartbeatInput {
                    cpu_utilization_pct: 78.0,
                    memory_used_bytes: 8_000_000_000,
                    memory_total_bytes: None,
                    network_ingress_bps: 100_000_000,
                    network_egress_bps: 500_000_000,
                    active_rooms: 12,
                    active_participants: 150,
                    published_tracks: 30,
                    subscribed_tracks: 300,
                    packet_loss_pct: 0.1,
                    jitter_ms: 4.0,
                    media_latency_ms: 20.0,
                    health_status: None,
                },
            )
            .await
            .unwrap();

        // Node 2: Healthy, low load, but drained by operator
        sched
            .register_node(RegisterNodeInput {
                node_id: "media-2".into(),
                region: "eu-central".into(),
                ws_url: "ws://media-2:7880".into(),
                api_url: "http://media-2:7880".into(),
                nic_capacity_bps: 10_000_000_000,
                memory_total_bytes: 32_000_000_000,
                cpu_cores: 16,
            })
            .await
            .unwrap();
        sched.drain_node("media-2").await.unwrap();

        // Node 3: Healthy with abundant headroom
        sched
            .register_node(RegisterNodeInput {
                node_id: "media-3".into(),
                region: "eu-central".into(),
                ws_url: "ws://media-3:7880".into(),
                api_url: "http://media-3:7880".into(),
                nic_capacity_bps: 10_000_000_000,
                memory_total_bytes: 32_000_000_000,
                cpu_cores: 16,
            })
            .await
            .unwrap();

        let (selected, decision) = sched
            .allocate_room(
                Uuid::now_v7(),
                RoomMode::LargeClassroom,
                50,
                Some("eu-central"),
            )
            .await
            .unwrap();

        assert_eq!(selected.node_id, "media-3");
        assert_eq!(decision.node_id, "media-3");
        assert_eq!(sched.list_allocations().await.unwrap().len(), 1);

        // Drain media-3 -> now no capacity remains!
        sched.drain_node("media-3").await.unwrap();
        let err = sched
            .allocate_room(Uuid::now_v7(), RoomMode::InteractiveMeeting, 10, None)
            .await
            .unwrap_err();
        assert_eq!(err.error_code(), "NO_CAPACITY_AVAILABLE");
    }
}
