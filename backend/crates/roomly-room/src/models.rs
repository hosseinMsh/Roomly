use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomMode {
    InteractiveMeeting,
    LargeClassroom,
    Webinar,
}

impl RoomMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InteractiveMeeting => "interactive_meeting",
            Self::LargeClassroom => "large_classroom",
            Self::Webinar => "webinar",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "interactive_meeting" => Some(Self::InteractiveMeeting),
            "large_classroom" => Some(Self::LargeClassroom),
            "webinar" => Some(Self::Webinar),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomStatus {
    Scheduled,
    Live,
    Ended,
    Cancelled,
}

impl RoomStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Scheduled => "scheduled",
            Self::Live => "live",
            Self::Ended => "ended",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "scheduled" => Some(Self::Scheduled),
            "live" => Some(Self::Live),
            "ended" => Some(Self::Ended),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticipantRole {
    Host,
    CoHost,
    Teacher,
    Presenter,
    Student,
    Viewer,
}

impl ParticipantRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Host => "host",
            Self::CoHost => "co_host",
            Self::Teacher => "teacher",
            Self::Presenter => "presenter",
            Self::Student => "student",
            Self::Viewer => "viewer",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "host" => Some(Self::Host),
            "co_host" => Some(Self::CoHost),
            "teacher" => Some(Self::Teacher),
            "presenter" => Some(Self::Presenter),
            "student" => Some(Self::Student),
            "viewer" => Some(Self::Viewer),
            _ => None,
        }
    }

    pub fn can_moderate(&self) -> bool {
        matches!(self, Self::Host | Self::CoHost | Self::Teacher)
    }

    pub fn media_grants(&self, mode: RoomMode) -> MediaGrantPolicy {
        let can_publish = match mode {
            RoomMode::InteractiveMeeting => true,
            RoomMode::LargeClassroom | RoomMode::Webinar => matches!(
                self,
                Self::Host | Self::CoHost | Self::Teacher | Self::Presenter
            ),
        };
        MediaGrantPolicy {
            can_publish,
            can_subscribe: true,
            can_publish_data: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaGrantPolicy {
    pub can_publish: bool,
    pub can_subscribe: bool,
    pub can_publish_data: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub room_id: Uuid,
    pub org_id: Uuid,
    pub host_user_id: Uuid,
    pub title: String,
    pub mode: RoomMode,
    pub status: RoomStatus,
    pub assigned_node_id: Option<String>,
    pub max_participants: i32,
    pub chat_enabled: bool,
    pub recording_enabled: bool,
    pub scheduled_start_at: Option<DateTime<Utc>>,
    pub started_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomParticipant {
    pub room_id: Uuid,
    pub user_id: Uuid,
    pub role: ParticipantRole,
    pub is_banned: bool,
    pub joined_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandRaiseStatus {
    Pending,
    Approved,
    Denied,
    Lowered,
}

impl HandRaiseStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Denied => "denied",
            Self::Lowered => "lowered",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "pending" => Some(Self::Pending),
            "approved" => Some(Self::Approved),
            "denied" => Some(Self::Denied),
            "lowered" => Some(Self::Lowered),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandRaiseRequest {
    pub room_id: Uuid,
    pub user_id: Uuid,
    pub status: HandRaiseStatus,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomInvitation {
    pub invite_id: Uuid,
    pub room_id: Uuid,
    pub token_hash: String,
    pub role: ParticipantRole,
    pub expires_at: DateTime<Utc>,
    pub max_uses: i32,
    pub uses: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateRoomInput {
    pub org_id: Uuid,
    pub host_user_id: Uuid,
    pub title: String,
    pub mode: RoomMode,
    pub max_participants: Option<i32>,
    pub chat_enabled: Option<bool>,
    pub recording_enabled: Option<bool>,
    pub scheduled_start_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateInviteInput {
    pub role: ParticipantRole,
    pub ttl_hours: Option<i64>,
    pub max_uses: Option<i32>,
}
