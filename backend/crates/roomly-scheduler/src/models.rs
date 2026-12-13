use chrono::{DateTime, Utc};
use roomly_room::RoomMode;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeHealthStatus {
    Healthy,
    Degraded,
    Draining,
    Unhealthy,
}

impl NodeHealthStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Healthy => "healthy",
            Self::Degraded => "degraded",
            Self::Draining => "draining",
            Self::Unhealthy => "unhealthy",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "healthy" => Some(Self::Healthy),
            "degraded" => Some(Self::Degraded),
            "draining" => Some(Self::Draining),
            "unhealthy" => Some(Self::Unhealthy),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaNode {
    pub node_id: String,
    pub region: String,
    pub ws_url: String,
    pub api_url: String,
    pub nic_capacity_bps: i64,
    pub memory_total_bytes: i64,
    pub cpu_cores: i32,
    pub cpu_utilization_pct: f64,
    pub memory_used_bytes: i64,
    pub network_ingress_bps: i64,
    pub network_egress_bps: i64,
    pub active_rooms: i32,
    pub active_participants: i32,
    pub published_tracks: i32,
    pub subscribed_tracks: i32,
    pub packet_loss_pct: f64,
    pub jitter_ms: f64,
    pub media_latency_ms: f64,
    pub health_status: NodeHealthStatus,
    pub last_heartbeat_at: DateTime<Utc>,
    pub registered_at: DateTime<Utc>,
}

/// Scenario-specific estimated incremental cost used by the capacity scheduler.
#[derive(Debug, Clone, Copy)]
pub struct CapacityProfile {
    pub cpu_pct_per_participant: f64,
    pub egress_bps_per_participant: f64,
    pub memory_bytes_per_participant: f64,
}

impl CapacityProfile {
    pub fn for_mode(mode: RoomMode) -> Self {
        match mode {
            RoomMode::InteractiveMeeting => Self {
                cpu_pct_per_participant: 0.45,
                egress_bps_per_participant: 1_800_000.0,
                memory_bytes_per_participant: 8_000_000.0,
            },
            RoomMode::LargeClassroom => Self {
                cpu_pct_per_participant: 0.20,
                egress_bps_per_participant: 1_400_000.0,
                memory_bytes_per_participant: 4_000_000.0,
            },
            RoomMode::Webinar => Self {
                cpu_pct_per_participant: 0.15,
                egress_bps_per_participant: 1_600_000.0,
                memory_bytes_per_participant: 3_000_000.0,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllocationDecision {
    pub decision_id: Uuid,
    pub room_id: Uuid,
    pub node_id: String,
    pub mode: RoomMode,
    pub expected_participants: i32,
    pub score: f64,
    pub reason: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RegisterNodeInput {
    pub node_id: String,
    pub region: String,
    pub ws_url: String,
    pub api_url: String,
    pub nic_capacity_bps: i64,
    pub memory_total_bytes: i64,
    pub cpu_cores: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HeartbeatInput {
    pub cpu_utilization_pct: f64,
    pub memory_used_bytes: i64,
    pub memory_total_bytes: Option<i64>,
    pub network_ingress_bps: i64,
    pub network_egress_bps: i64,
    pub active_rooms: i32,
    pub active_participants: i32,
    pub published_tracks: i32,
    pub subscribed_tracks: i32,
    pub packet_loss_pct: f64,
    pub jitter_ms: f64,
    pub media_latency_ms: f64,
    pub health_status: Option<NodeHealthStatus>,
}
