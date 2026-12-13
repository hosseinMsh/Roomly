use crate::state::AppState;
use roomly_common::auth::verify_access_token;
use roomly_proto::common::v1 as common_pb;
use roomly_proto::identity::v1::{
    VerifyAccessTokenRequest, VerifyAccessTokenResponse,
    identity_service_server::{IdentityService, IdentityServiceServer},
};
use roomly_proto::scheduler::v1::{
    AllocateRoomRequest, AllocateRoomResponse, DrainNodeRequest, DrainNodeResponse,
    RegisterNodeRequest, RegisterNodeResponse, ReportHeartbeatRequest, ReportHeartbeatResponse,
    scheduler_service_server::{SchedulerService, SchedulerServiceServer},
};
use roomly_room::RoomMode;
use roomly_scheduler::{HeartbeatInput, NodeHealthStatus, RegisterNodeInput};
use std::sync::Arc;
use tonic::{Request, Response, Status};
use uuid::Uuid;

pub struct IdentityGrpc {
    state: Arc<AppState>,
}

#[tonic::async_trait]
impl IdentityService for IdentityGrpc {
    async fn verify_access_token(
        &self,
        request: Request<VerifyAccessTokenRequest>,
    ) -> Result<Response<VerifyAccessTokenResponse>, Status> {
        let tok = &request.get_ref().token;
        match verify_access_token(
            tok,
            &self.state.config.jwt_secret,
            &self.state.config.jwt_issuer,
            &self.state.config.jwt_audience,
        ) {
            Ok(claims) => {
                let active = self
                    .state
                    .identity
                    .is_session_active(claims.sid)
                    .await
                    .unwrap_or(false);
                Ok(Response::new(VerifyAccessTokenResponse {
                    valid: active,
                    user_id: claims.sub.to_string(),
                    session_id: claims.sid.to_string(),
                    expires_at_unix: claims.exp,
                }))
            }
            Err(_) => Ok(Response::new(VerifyAccessTokenResponse {
                valid: false,
                user_id: String::new(),
                session_id: String::new(),
                expires_at_unix: 0,
            })),
        }
    }
}

pub struct SchedulerGrpc {
    state: Arc<AppState>,
}

#[tonic::async_trait]
impl SchedulerService for SchedulerGrpc {
    async fn register_node(
        &self,
        request: Request<RegisterNodeRequest>,
    ) -> Result<Response<RegisterNodeResponse>, Status> {
        let req = request.into_inner();
        self.state
            .scheduler
            .register_node(RegisterNodeInput {
                node_id: req.node_id,
                region: req.region,
                ws_url: req.ws_url,
                api_url: req.api_url,
                nic_capacity_bps: req.nic_capacity_bps as i64,
                memory_total_bytes: req.memory_total_bytes as i64,
                cpu_cores: req.cpu_cores as i32,
            })
            .await
            .map_err(Status::from)?;

        Ok(Response::new(RegisterNodeResponse {
            accepted: true,
            heartbeat_interval_secs: 5,
        }))
    }

    async fn report_heartbeat(
        &self,
        request: Request<ReportHeartbeatRequest>,
    ) -> Result<Response<ReportHeartbeatResponse>, Status> {
        let req = request.into_inner();
        let health = match common_pb::NodeHealthStatus::try_from(req.health_status).ok() {
            Some(common_pb::NodeHealthStatus::Healthy) => Some(NodeHealthStatus::Healthy),
            Some(common_pb::NodeHealthStatus::Degraded) => Some(NodeHealthStatus::Degraded),
            Some(common_pb::NodeHealthStatus::Draining) => Some(NodeHealthStatus::Draining),
            Some(common_pb::NodeHealthStatus::Unhealthy) => Some(NodeHealthStatus::Unhealthy),
            _ => None,
        };

        let node = self
            .state
            .scheduler
            .report_heartbeat(
                &req.node_id,
                HeartbeatInput {
                    cpu_utilization_pct: req.cpu_utilization_pct,
                    memory_used_bytes: req.memory_used_bytes as i64,
                    memory_total_bytes: Some(req.memory_total_bytes as i64),
                    network_ingress_bps: req.network_ingress_bps as i64,
                    network_egress_bps: req.network_egress_bps as i64,
                    active_rooms: req.active_rooms as i32,
                    active_participants: req.active_participants as i32,
                    published_tracks: req.published_tracks as i32,
                    subscribed_tracks: req.subscribed_tracks as i32,
                    packet_loss_pct: req.packet_loss_pct,
                    jitter_ms: req.jitter_ms,
                    media_latency_ms: req.media_latency_ms,
                    health_status: health,
                },
            )
            .await
            .map_err(Status::from)?;

        Ok(Response::new(ReportHeartbeatResponse {
            acknowledged: true,
            should_drain: node.health_status == NodeHealthStatus::Draining,
        }))
    }

    async fn allocate_room(
        &self,
        request: Request<AllocateRoomRequest>,
    ) -> Result<Response<AllocateRoomResponse>, Status> {
        let req = request.into_inner();
        let room_id = Uuid::parse_str(&req.room_id)
            .map_err(|_| Status::invalid_argument("invalid room_id UUID"))?;
        let mode = match common_pb::RoomMode::try_from(req.mode).ok() {
            Some(common_pb::RoomMode::LargeClassroom) => RoomMode::LargeClassroom,
            Some(common_pb::RoomMode::Webinar) => RoomMode::Webinar,
            _ => RoomMode::InteractiveMeeting,
        };
        let region = if req.preferred_region.is_empty() {
            None
        } else {
            Some(req.preferred_region.as_str())
        };

        let (node, decision) = self
            .state
            .scheduler
            .allocate_room(room_id, mode, req.expected_participants as i32, region)
            .await
            .map_err(Status::from)?;

        Ok(Response::new(AllocateRoomResponse {
            node_id: node.node_id,
            ws_url: node.ws_url,
            api_url: node.api_url,
            score: decision.score,
        }))
    }

    async fn drain_node(
        &self,
        request: Request<DrainNodeRequest>,
    ) -> Result<Response<DrainNodeResponse>, Status> {
        let req = request.into_inner();
        let node = self
            .state
            .scheduler
            .drain_node(&req.node_id)
            .await
            .map_err(Status::from)?;
        Ok(Response::new(DrainNodeResponse {
            draining: node.health_status == NodeHealthStatus::Draining,
            active_rooms: node.active_rooms as u32,
        }))
    }
}

pub fn build_grpc_router(state: Arc<AppState>) -> tonic::transport::server::Router {
    tonic::transport::Server::builder()
        .add_service(IdentityServiceServer::new(IdentityGrpc {
            state: state.clone(),
        }))
        .add_service(SchedulerServiceServer::new(SchedulerGrpc { state }))
}
