use crate::models::{
    HandRaiseRequest, HandRaiseStatus, ParticipantRole, Room, RoomInvitation, RoomMode,
    RoomParticipant, RoomStatus,
};
use async_trait::async_trait;
use chrono::Utc;
use roomly_common::{AppError, AppResult};
use sqlx::{PgPool, Row};
use std::collections::HashMap;
use tokio::sync::RwLock;
use uuid::Uuid;

#[async_trait]
pub trait RoomRepository: Send + Sync {
    async fn create_room(&self, room: Room, host_role: ParticipantRole) -> AppResult<()>;
    async fn get_room(&self, room_id: Uuid) -> AppResult<Option<Room>>;
    async fn list_org_rooms(&self, org_id: Uuid) -> AppResult<Vec<Room>>;
    async fn update_room(&self, room: Room) -> AppResult<Room>;

    async fn get_participant(
        &self,
        room_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<Option<RoomParticipant>>;
    async fn upsert_participant(&self, participant: RoomParticipant) -> AppResult<()>;
    async fn list_participants(&self, room_id: Uuid) -> AppResult<Vec<RoomParticipant>>;

    async fn create_invitation(&self, invite: RoomInvitation) -> AppResult<()>;
    async fn consume_invitation(&self, token_hash: &str) -> AppResult<Option<RoomInvitation>>;

    async fn upsert_hand_raise(&self, hr: HandRaiseRequest) -> AppResult<()>;
    async fn list_hand_raises(&self, room_id: Uuid) -> AppResult<Vec<HandRaiseRequest>>;
}

#[derive(Default)]
struct MemoryRoomState {
    rooms: HashMap<Uuid, Room>,
    participants: HashMap<(Uuid, Uuid), RoomParticipant>,
    invitations_by_hash: HashMap<String, RoomInvitation>,
    hand_raises: HashMap<(Uuid, Uuid), HandRaiseRequest>,
}

#[derive(Default)]
pub struct InMemoryRoomRepo {
    state: RwLock<MemoryRoomState>,
}

impl InMemoryRoomRepo {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl RoomRepository for InMemoryRoomRepo {
    async fn create_room(&self, room: Room, host_role: ParticipantRole) -> AppResult<()> {
        let mut guard = self.state.write().await;
        let room_id = room.room_id;
        let host_id = room.host_user_id;
        guard.rooms.insert(room_id, room);
        guard.participants.insert(
            (room_id, host_id),
            RoomParticipant {
                room_id,
                user_id: host_id,
                role: host_role,
                is_banned: false,
                joined_at: Utc::now(),
            },
        );
        Ok(())
    }

    async fn get_room(&self, room_id: Uuid) -> AppResult<Option<Room>> {
        let guard = self.state.read().await;
        Ok(guard.rooms.get(&room_id).cloned())
    }

    async fn list_org_rooms(&self, org_id: Uuid) -> AppResult<Vec<Room>> {
        let guard = self.state.read().await;
        let mut list: Vec<_> = guard
            .rooms
            .values()
            .filter(|r| r.org_id == org_id)
            .cloned()
            .collect();
        list.sort_by_key(|r| std::cmp::Reverse(r.created_at));
        Ok(list)
    }

    async fn update_room(&self, room: Room) -> AppResult<Room> {
        let mut guard = self.state.write().await;
        guard.rooms.insert(room.room_id, room.clone());
        Ok(room)
    }

    async fn get_participant(
        &self,
        room_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<Option<RoomParticipant>> {
        let guard = self.state.read().await;
        Ok(guard.participants.get(&(room_id, user_id)).cloned())
    }

    async fn upsert_participant(&self, participant: RoomParticipant) -> AppResult<()> {
        let mut guard = self.state.write().await;
        guard
            .participants
            .insert((participant.room_id, participant.user_id), participant);
        Ok(())
    }

    async fn list_participants(&self, room_id: Uuid) -> AppResult<Vec<RoomParticipant>> {
        let guard = self.state.read().await;
        Ok(guard
            .participants
            .values()
            .filter(|p| p.room_id == room_id)
            .cloned()
            .collect())
    }

    async fn create_invitation(&self, invite: RoomInvitation) -> AppResult<()> {
        let mut guard = self.state.write().await;
        guard
            .invitations_by_hash
            .insert(invite.token_hash.clone(), invite);
        Ok(())
    }

    async fn consume_invitation(&self, token_hash: &str) -> AppResult<Option<RoomInvitation>> {
        let mut guard = self.state.write().await;
        let Some(inv) = guard.invitations_by_hash.get_mut(token_hash) else {
            return Ok(None);
        };
        if inv.expires_at <= Utc::now() || inv.uses >= inv.max_uses {
            return Err(AppError::bad_request(
                "INVITE_EXPIRED_OR_EXHAUSTED",
                "Invitation has expired or reached max uses.",
            ));
        }
        inv.uses += 1;
        Ok(Some(inv.clone()))
    }

    async fn upsert_hand_raise(&self, hr: HandRaiseRequest) -> AppResult<()> {
        let mut guard = self.state.write().await;
        guard.hand_raises.insert((hr.room_id, hr.user_id), hr);
        Ok(())
    }

    async fn list_hand_raises(&self, room_id: Uuid) -> AppResult<Vec<HandRaiseRequest>> {
        let guard = self.state.read().await;
        Ok(guard
            .hand_raises
            .values()
            .filter(|h| h.room_id == room_id)
            .cloned()
            .collect())
    }
}

pub struct PgRoomRepo {
    pool: PgPool,
}

impl PgRoomRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn map_sqlx(err: sqlx::Error) -> AppError {
    AppError::Internal(format!("room database error: {err}"))
}

fn row_to_room(r: &sqlx::postgres::PgRow) -> AppResult<Room> {
    let mode_str: &str = r.get("mode");
    let status_str: &str = r.get("status");
    Ok(Room {
        room_id: r.get("room_id"),
        org_id: r.get("org_id"),
        host_user_id: r.get("host_user_id"),
        title: r.get("title"),
        mode: RoomMode::parse(mode_str)
            .ok_or_else(|| AppError::Internal("invalid room mode in DB".into()))?,
        status: RoomStatus::parse(status_str)
            .ok_or_else(|| AppError::Internal("invalid room status in DB".into()))?,
        assigned_node_id: r.get("assigned_node_id"),
        max_participants: r.get("max_participants"),
        chat_enabled: r.get("chat_enabled"),
        recording_enabled: r.get("recording_enabled"),
        scheduled_start_at: r.get("scheduled_start_at"),
        started_at: r.get("started_at"),
        ended_at: r.get("ended_at"),
        created_at: r.get("created_at"),
    })
}

#[async_trait]
impl RoomRepository for PgRoomRepo {
    async fn create_room(&self, room: Room, host_role: ParticipantRole) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx)?;
        sqlx::query(
            "INSERT INTO rooms.rooms (room_id, org_id, host_user_id, title, mode, status, assigned_node_id, max_participants, chat_enabled, recording_enabled, scheduled_start_at, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(room.room_id)
        .bind(room.org_id)
        .bind(room.host_user_id)
        .bind(&room.title)
        .bind(room.mode.as_str())
        .bind(room.status.as_str())
        .bind(&room.assigned_node_id)
        .bind(room.max_participants)
        .bind(room.chat_enabled)
        .bind(room.recording_enabled)
        .bind(room.scheduled_start_at)
        .bind(room.created_at)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        sqlx::query(
            "INSERT INTO rooms.room_participants (room_id, user_id, role, is_banned) VALUES ($1, $2, $3, FALSE)",
        )
        .bind(room.room_id)
        .bind(room.host_user_id)
        .bind(host_role.as_str())
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        tx.commit().await.map_err(map_sqlx)?;
        Ok(())
    }

    async fn get_room(&self, room_id: Uuid) -> AppResult<Option<Room>> {
        let row = sqlx::query("SELECT * FROM rooms.rooms WHERE room_id = $1")
            .bind(room_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx)?;
        row.as_ref().map(row_to_room).transpose()
    }

    async fn list_org_rooms(&self, org_id: Uuid) -> AppResult<Vec<Room>> {
        let rows = sqlx::query(
            "SELECT * FROM rooms.rooms WHERE org_id = $1 ORDER BY created_at DESC LIMIT 100",
        )
        .bind(org_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;
        rows.iter().map(row_to_room).collect()
    }

    async fn update_room(&self, room: Room) -> AppResult<Room> {
        sqlx::query(
            "UPDATE rooms.rooms SET status = $2, assigned_node_id = $3, chat_enabled = $4, recording_enabled = $5, started_at = $6, ended_at = $7 WHERE room_id = $1",
        )
        .bind(room.room_id)
        .bind(room.status.as_str())
        .bind(&room.assigned_node_id)
        .bind(room.chat_enabled)
        .bind(room.recording_enabled)
        .bind(room.started_at)
        .bind(room.ended_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(room)
    }

    async fn get_participant(
        &self,
        room_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<Option<RoomParticipant>> {
        let row = sqlx::query(
            "SELECT room_id, user_id, role, is_banned, joined_at FROM rooms.room_participants WHERE room_id = $1 AND user_id = $2",
        )
        .bind(room_id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        row.map(|r| {
            let role_str: &str = r.get("role");
            Ok(RoomParticipant {
                room_id: r.get("room_id"),
                user_id: r.get("user_id"),
                role: ParticipantRole::parse(role_str)
                    .ok_or_else(|| AppError::Internal("invalid role in DB".into()))?,
                is_banned: r.get("is_banned"),
                joined_at: r.get("joined_at"),
            })
        })
        .transpose()
    }

    async fn upsert_participant(&self, participant: RoomParticipant) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO rooms.room_participants (room_id, user_id, role, is_banned, joined_at) VALUES ($1, $2, $3, $4, $5) ON CONFLICT (room_id, user_id) DO UPDATE SET role = EXCLUDED.role, is_banned = EXCLUDED.is_banned",
        )
        .bind(participant.room_id)
        .bind(participant.user_id)
        .bind(participant.role.as_str())
        .bind(participant.is_banned)
        .bind(participant.joined_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn list_participants(&self, room_id: Uuid) -> AppResult<Vec<RoomParticipant>> {
        let rows = sqlx::query(
            "SELECT room_id, user_id, role, is_banned, joined_at FROM rooms.room_participants WHERE room_id = $1",
        )
        .bind(room_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        rows.into_iter()
            .map(|r| {
                let role_str: &str = r.get("role");
                Ok(RoomParticipant {
                    room_id: r.get("room_id"),
                    user_id: r.get("user_id"),
                    role: ParticipantRole::parse(role_str)
                        .ok_or_else(|| AppError::Internal("invalid role in DB".into()))?,
                    is_banned: r.get("is_banned"),
                    joined_at: r.get("joined_at"),
                })
            })
            .collect()
    }

    async fn create_invitation(&self, invite: RoomInvitation) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO rooms.room_invitations (invite_id, room_id, token_hash, role, expires_at, max_uses, uses, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(invite.invite_id)
        .bind(invite.room_id)
        .bind(&invite.token_hash)
        .bind(invite.role.as_str())
        .bind(invite.expires_at)
        .bind(invite.max_uses)
        .bind(invite.uses)
        .bind(invite.created_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn consume_invitation(&self, token_hash: &str) -> AppResult<Option<RoomInvitation>> {
        let row = sqlx::query(
            "UPDATE rooms.room_invitations SET uses = uses + 1 WHERE token_hash = $1 AND expires_at > NOW() AND uses < max_uses RETURNING invite_id, room_id, token_hash, role, expires_at, max_uses, uses, created_at",
        )
        .bind(token_hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        row.map(|r| {
            let role_str: &str = r.get("role");
            Ok(RoomInvitation {
                invite_id: r.get("invite_id"),
                room_id: r.get("room_id"),
                token_hash: r.get("token_hash"),
                role: ParticipantRole::parse(role_str)
                    .ok_or_else(|| AppError::Internal("invalid role in DB".into()))?,
                expires_at: r.get("expires_at"),
                max_uses: r.get("max_uses"),
                uses: r.get("uses"),
                created_at: r.get("created_at"),
            })
        })
        .transpose()
    }

    async fn upsert_hand_raise(&self, hr: HandRaiseRequest) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO rooms.hand_raises (room_id, user_id, status, updated_at) VALUES ($1, $2, $3, $4) ON CONFLICT (room_id, user_id) DO UPDATE SET status = EXCLUDED.status, updated_at = EXCLUDED.updated_at",
        )
        .bind(hr.room_id)
        .bind(hr.user_id)
        .bind(hr.status.as_str())
        .bind(hr.updated_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn list_hand_raises(&self, room_id: Uuid) -> AppResult<Vec<HandRaiseRequest>> {
        let rows = sqlx::query(
            "SELECT room_id, user_id, status, updated_at FROM rooms.hand_raises WHERE room_id = $1",
        )
        .bind(room_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        rows.into_iter()
            .map(|r| {
                let status_str: &str = r.get("status");
                Ok(HandRaiseRequest {
                    room_id: r.get("room_id"),
                    user_id: r.get("user_id"),
                    status: HandRaiseStatus::parse(status_str)
                        .ok_or_else(|| AppError::Internal("invalid hand raise status".into()))?,
                    updated_at: r.get("updated_at"),
                })
            })
            .collect()
    }
}
