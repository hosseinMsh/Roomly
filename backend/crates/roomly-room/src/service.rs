use crate::models::{
    CreateInviteInput, CreateRoomInput, HandRaiseRequest, HandRaiseStatus, MediaGrantPolicy,
    ParticipantRole, Room, RoomInvitation, RoomMode, RoomParticipant, RoomStatus,
};
use crate::repo::RoomRepository;
use chrono::{Duration, Utc};
use roomly_common::{
    AppError, AppResult,
    auth::{generate_opaque_token, sha256_hex},
};
use std::sync::Arc;
use uuid::Uuid;

pub struct RoomAppService {
    repo: Arc<dyn RoomRepository>,
}

impl RoomAppService {
    pub fn new(repo: Arc<dyn RoomRepository>) -> Self {
        Self { repo }
    }

    pub async fn create_room(&self, input: CreateRoomInput) -> AppResult<Room> {
        let title = input.title.trim();
        if title.len() < 2 || title.len() > 140 {
            return Err(AppError::bad_request(
                "INVALID_ROOM_TITLE",
                "Room title must be between 2 and 140 characters.",
            ));
        }

        let max_participants = input.max_participants.unwrap_or(match input.mode {
            RoomMode::InteractiveMeeting => 50,
            RoomMode::LargeClassroom => 250,
            RoomMode::Webinar => 1000,
        });
        if !(2..=5000).contains(&max_participants) {
            return Err(AppError::bad_request(
                "INVALID_MAX_PARTICIPANTS",
                "max_participants must be between 2 and 5000.",
            ));
        }

        let host_role = match input.mode {
            RoomMode::LargeClassroom => ParticipantRole::Teacher,
            RoomMode::InteractiveMeeting | RoomMode::Webinar => ParticipantRole::Host,
        };

        let room = Room {
            room_id: Uuid::now_v7(),
            org_id: input.org_id,
            host_user_id: input.host_user_id,
            title: title.to_string(),
            mode: input.mode,
            status: RoomStatus::Scheduled,
            assigned_node_id: None,
            max_participants,
            chat_enabled: input.chat_enabled.unwrap_or(true),
            recording_enabled: input.recording_enabled.unwrap_or(false),
            scheduled_start_at: input.scheduled_start_at,
            started_at: None,
            ended_at: None,
            created_at: Utc::now(),
        };

        self.repo.create_room(room.clone(), host_role).await?;
        Ok(room)
    }

    pub async fn get_room(&self, room_id: Uuid) -> AppResult<Room> {
        self.repo
            .get_room(room_id)
            .await?
            .ok_or_else(|| AppError::not_found("ROOM_NOT_FOUND", "Room not found."))
    }

    pub async fn list_org_rooms(&self, org_id: Uuid) -> AppResult<Vec<Room>> {
        self.repo.list_org_rooms(org_id).await
    }

    pub async fn start_room(
        &self,
        room_id: Uuid,
        actor_user_id: Uuid,
        assigned_node_id: String,
    ) -> AppResult<Room> {
        let mut room = self.get_room(room_id).await?;
        self.require_moderator(room_id, actor_user_id).await?;

        if room.status != RoomStatus::Scheduled {
            return Err(AppError::conflict(
                "INVALID_ROOM_TRANSITION",
                format!("Cannot start a room in status '{}'.", room.status.as_str()),
            ));
        }

        room.status = RoomStatus::Live;
        room.assigned_node_id = Some(assigned_node_id);
        room.started_at = Some(Utc::now());
        self.repo.update_room(room).await
    }

    pub async fn end_room(&self, room_id: Uuid, actor_user_id: Uuid) -> AppResult<Room> {
        let mut room = self.get_room(room_id).await?;
        self.require_moderator(room_id, actor_user_id).await?;

        if room.status != RoomStatus::Live {
            return Err(AppError::conflict(
                "INVALID_ROOM_TRANSITION",
                format!("Cannot end a room in status '{}'.", room.status.as_str()),
            ));
        }

        room.status = RoomStatus::Ended;
        room.ended_at = Some(Utc::now());
        self.repo.update_room(room).await
    }

    pub async fn cancel_room(&self, room_id: Uuid, actor_user_id: Uuid) -> AppResult<Room> {
        let mut room = self.get_room(room_id).await?;
        self.require_moderator(room_id, actor_user_id).await?;

        if room.status != RoomStatus::Scheduled {
            return Err(AppError::conflict(
                "INVALID_ROOM_TRANSITION",
                "Only scheduled rooms can be cancelled.",
            ));
        }
        room.status = RoomStatus::Cancelled;
        self.repo.update_room(room).await
    }

    pub async fn create_invitation(
        &self,
        room_id: Uuid,
        actor_user_id: Uuid,
        input: CreateInviteInput,
    ) -> AppResult<(RoomInvitation, String)> {
        self.get_room(room_id).await?;
        self.require_moderator(room_id, actor_user_id).await?;

        let raw_token = generate_opaque_token();
        let ttl_hours = input.ttl_hours.unwrap_or(24).clamp(1, 720);
        let max_uses = input.max_uses.unwrap_or(50).clamp(1, 5000);

        let invite = RoomInvitation {
            invite_id: Uuid::now_v7(),
            room_id,
            token_hash: sha256_hex(&raw_token),
            role: input.role,
            expires_at: Utc::now() + Duration::hours(ttl_hours),
            max_uses,
            uses: 0,
            created_at: Utc::now(),
        };
        self.repo.create_invitation(invite.clone()).await?;
        Ok((invite, raw_token))
    }

    pub async fn redeem_invitation(
        &self,
        raw_token: &str,
        user_id: Uuid,
    ) -> AppResult<RoomParticipant> {
        let token_hash = sha256_hex(raw_token);
        let invite = self
            .repo
            .consume_invitation(&token_hash)
            .await?
            .ok_or_else(|| {
                AppError::not_found("INVALID_INVITATION", "Invitation token is invalid.")
            })?;

        if let Some(existing) = self.repo.get_participant(invite.room_id, user_id).await?
            && existing.is_banned
        {
            return Err(AppError::forbidden(
                "PARTICIPANT_BANNED",
                "You are banned from this room.",
            ));
        }

        let participant = RoomParticipant {
            room_id: invite.room_id,
            user_id,
            role: invite.role,
            is_banned: false,
            joined_at: Utc::now(),
        };
        self.repo.upsert_participant(participant.clone()).await?;
        Ok(participant)
    }

    /// Authorize join for an org member (or invited participant) and compute media permissions.
    pub async fn authorize_join(
        &self,
        room_id: Uuid,
        user_id: Uuid,
        is_org_member: bool,
    ) -> AppResult<(Room, ParticipantRole, MediaGrantPolicy)> {
        let room = self.get_room(room_id).await?;
        if room.status != RoomStatus::Live {
            return Err(AppError::conflict(
                "ROOM_NOT_LIVE",
                format!("Room is currently '{}'.", room.status.as_str()),
            ));
        }

        let participant = match self.repo.get_participant(room_id, user_id).await? {
            Some(p) => {
                if p.is_banned {
                    return Err(AppError::forbidden(
                        "PARTICIPANT_BANNED",
                        "You are banned from this room.",
                    ));
                }
                p
            }
            None => {
                if !is_org_member {
                    return Err(AppError::forbidden(
                        "ROOM_ACCESS_DENIED",
                        "You do not have access to this room.",
                    ));
                }
                let default_role = match room.mode {
                    RoomMode::InteractiveMeeting => ParticipantRole::Presenter,
                    RoomMode::LargeClassroom => ParticipantRole::Student,
                    RoomMode::Webinar => ParticipantRole::Viewer,
                };
                let p = RoomParticipant {
                    room_id,
                    user_id,
                    role: default_role,
                    is_banned: false,
                    joined_at: Utc::now(),
                };
                self.repo.upsert_participant(p.clone()).await?;
                p
            }
        };

        let grants = participant.role.media_grants(room.mode);
        Ok((room, participant.role, grants))
    }

    pub async fn set_participant_role(
        &self,
        room_id: Uuid,
        actor_user_id: Uuid,
        target_user_id: Uuid,
        new_role: ParticipantRole,
    ) -> AppResult<(RoomParticipant, MediaGrantPolicy)> {
        let room = self.get_room(room_id).await?;
        self.require_moderator(room_id, actor_user_id).await?;

        let existing = self.repo.get_participant(room_id, target_user_id).await?;
        let is_banned = existing.as_ref().is_some_and(|p| p.is_banned);
        if is_banned {
            return Err(AppError::conflict(
                "PARTICIPANT_BANNED",
                "Cannot promote a banned participant.",
            ));
        }

        let updated = RoomParticipant {
            room_id,
            user_id: target_user_id,
            role: new_role,
            is_banned: false,
            joined_at: existing.map_or_else(Utc::now, |p| p.joined_at),
        };
        self.repo.upsert_participant(updated.clone()).await?;
        Ok((updated, new_role.media_grants(room.mode)))
    }

    pub async fn ban_participant(
        &self,
        room_id: Uuid,
        actor_user_id: Uuid,
        target_user_id: Uuid,
    ) -> AppResult<()> {
        let room = self.get_room(room_id).await?;
        self.require_moderator(room_id, actor_user_id).await?;
        if target_user_id == room.host_user_id {
            return Err(AppError::forbidden(
                "CANNOT_BAN_HOST",
                "The room host cannot be banned.",
            ));
        }
        let existing = self.repo.get_participant(room_id, target_user_id).await?;
        let role = existing.map_or(ParticipantRole::Viewer, |p| p.role);
        self.repo
            .upsert_participant(RoomParticipant {
                room_id,
                user_id: target_user_id,
                role,
                is_banned: true,
                joined_at: Utc::now(),
            })
            .await
    }

    pub async fn submit_hand_raise(
        &self,
        room_id: Uuid,
        user_id: Uuid,
        raise: bool,
    ) -> AppResult<HandRaiseRequest> {
        let room = self.get_room(room_id).await?;
        if room.status != RoomStatus::Live {
            return Err(AppError::conflict("ROOM_NOT_LIVE", "Room is not live."));
        }
        let hr = HandRaiseRequest {
            room_id,
            user_id,
            status: if raise {
                HandRaiseStatus::Pending
            } else {
                HandRaiseStatus::Lowered
            },
            updated_at: Utc::now(),
        };
        self.repo.upsert_hand_raise(hr.clone()).await?;
        Ok(hr)
    }

    pub async fn resolve_hand_raise(
        &self,
        room_id: Uuid,
        actor_user_id: Uuid,
        student_user_id: Uuid,
        approve: bool,
    ) -> AppResult<(HandRaiseRequest, Option<MediaGrantPolicy>)> {
        let room = self.get_room(room_id).await?;
        self.require_moderator(room_id, actor_user_id).await?;

        let status = if approve {
            HandRaiseStatus::Approved
        } else {
            HandRaiseStatus::Denied
        };
        let hr = HandRaiseRequest {
            room_id,
            user_id: student_user_id,
            status,
            updated_at: Utc::now(),
        };
        self.repo.upsert_hand_raise(hr.clone()).await?;

        let grants = if approve {
            let (_, grants) = self
                .set_participant_role(
                    room_id,
                    actor_user_id,
                    student_user_id,
                    ParticipantRole::Presenter,
                )
                .await?;
            Some(grants)
        } else {
            None
        };
        let _ = room;
        Ok((hr, grants))
    }

    pub async fn list_hand_raises(&self, room_id: Uuid) -> AppResult<Vec<HandRaiseRequest>> {
        self.repo.list_hand_raises(room_id).await
    }

    pub async fn list_participants(&self, room_id: Uuid) -> AppResult<Vec<RoomParticipant>> {
        self.repo.list_participants(room_id).await
    }

    pub async fn set_chat_enabled(
        &self,
        room_id: Uuid,
        actor_user_id: Uuid,
        enabled: bool,
    ) -> AppResult<Room> {
        let mut room = self.get_room(room_id).await?;
        self.require_moderator(room_id, actor_user_id).await?;
        room.chat_enabled = enabled;
        self.repo.update_room(room).await
    }

    async fn require_moderator(&self, room_id: Uuid, user_id: Uuid) -> AppResult<()> {
        let participant = self
            .repo
            .get_participant(room_id, user_id)
            .await?
            .ok_or_else(|| {
                AppError::forbidden(
                    "MODERATOR_REQUIRED",
                    "Moderator privileges required for this action.",
                )
            })?;
        if participant.is_banned || !participant.role.can_moderate() {
            return Err(AppError::forbidden(
                "MODERATOR_REQUIRED",
                "Moderator privileges required for this action.",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::InMemoryRoomRepo;

    #[tokio::test]
    async fn classroom_lifecycle_hand_raise_and_ban() {
        let svc = RoomAppService::new(Arc::new(InMemoryRoomRepo::new()));
        let org_id = Uuid::now_v7();
        let teacher = Uuid::now_v7();
        let student = Uuid::now_v7();

        let room = svc
            .create_room(CreateRoomInput {
                org_id,
                host_user_id: teacher,
                title: "Distributed Systems Lecture 1".into(),
                mode: RoomMode::LargeClassroom,
                max_participants: Some(200),
                chat_enabled: Some(true),
                recording_enabled: Some(false),
                scheduled_start_at: None,
            })
            .await
            .unwrap();

        // Cannot join while scheduled
        let err = svc
            .authorize_join(room.room_id, student, true)
            .await
            .unwrap_err();
        assert_eq!(err.error_code(), "ROOM_NOT_LIVE");

        // Start room
        let live = svc
            .start_room(room.room_id, teacher, "media-node-1".into())
            .await
            .unwrap();
        assert_eq!(live.status, RoomStatus::Live);

        // Student joins receive-only
        let (_, role, grants) = svc
            .authorize_join(room.room_id, student, true)
            .await
            .unwrap();
        assert_eq!(role, ParticipantRole::Student);
        assert!(!grants.can_publish);
        assert!(grants.can_subscribe);

        // Student raises hand -> teacher approves -> student promoted to Presenter
        svc.submit_hand_raise(room.room_id, student, true)
            .await
            .unwrap();
        let (hr, new_grants) = svc
            .resolve_hand_raise(room.room_id, teacher, student, true)
            .await
            .unwrap();
        assert_eq!(hr.status, HandRaiseStatus::Approved);
        assert!(new_grants.unwrap().can_publish);

        // Ban prevents re-join
        svc.ban_participant(room.room_id, teacher, student)
            .await
            .unwrap();
        let err = svc
            .authorize_join(room.room_id, student, true)
            .await
            .unwrap_err();
        assert_eq!(err.error_code(), "PARTICIPANT_BANNED");

        // End room -> cannot restart ended room
        svc.end_room(room.room_id, teacher).await.unwrap();
        let err = svc
            .start_room(room.room_id, teacher, "media-node-1".into())
            .await
            .unwrap_err();
        assert_eq!(err.error_code(), "INVALID_ROOM_TRANSITION");
    }

    #[tokio::test]
    async fn invitation_redemption_respects_max_uses() {
        let svc = RoomAppService::new(Arc::new(InMemoryRoomRepo::new()));
        let teacher = Uuid::now_v7();
        let guest = Uuid::now_v7();
        let room = svc
            .create_room(CreateRoomInput {
                org_id: Uuid::now_v7(),
                host_user_id: teacher,
                title: "Guest Webinar".into(),
                mode: RoomMode::Webinar,
                max_participants: None,
                chat_enabled: None,
                recording_enabled: None,
                scheduled_start_at: None,
            })
            .await
            .unwrap();

        let (_, raw_token) = svc
            .create_invitation(
                room.room_id,
                teacher,
                CreateInviteInput {
                    role: ParticipantRole::Presenter,
                    ttl_hours: Some(2),
                    max_uses: Some(1),
                },
            )
            .await
            .unwrap();

        let p = svc.redeem_invitation(&raw_token, guest).await.unwrap();
        assert_eq!(p.role, ParticipantRole::Presenter);

        // Second redemption rejected
        let err = svc
            .redeem_invitation(&raw_token, Uuid::now_v7())
            .await
            .unwrap_err();
        assert_eq!(err.error_code(), "INVITE_EXPIRED_OR_EXHAUSTED");
    }
}
