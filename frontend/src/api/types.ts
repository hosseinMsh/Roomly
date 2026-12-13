export type RoomMode = 'interactive_meeting' | 'large_classroom' | 'webinar';
export type RoomStatus = 'scheduled' | 'live' | 'ended' | 'cancelled';
export type ParticipantRole = 'host' | 'co_host' | 'teacher' | 'presenter' | 'student' | 'viewer';

export interface UserProfile {
  user_id: string;
  email: string;
  display_name: string;
  avatar_key: string | null;
  locale: 'en' | 'fa';
  timezone: string;
}

export interface AuthTokens {
  access_token: string;
  expires_in_secs: number;
  refresh_token: string;
  session_id: string;
  user: UserProfile;
}

export interface Organization {
  org_id: string;
  name: string;
  slug: string;
  storage_quota_bytes: number;
  recording_retention_days: number;
}

export interface Room {
  room_id: string;
  org_id: string;
  host_user_id: string;
  title: string;
  mode: RoomMode;
  status: RoomStatus;
  assigned_node_id: string | null;
  max_participants: number;
  chat_enabled: boolean;
  recording_enabled: boolean;
  created_at: string;
}

export interface JoinRoomResponse {
  room: Room;
  role: ParticipantRole;
  can_publish: boolean;
  can_subscribe: boolean;
  media: {
    ws_url: string;
    token: string;
    expires_at_unix: number;
    ice_servers: Array<{
      urls: string[];
      username?: string;
      credential?: string;
    }>;
  };
}

export interface RoomParticipant {
  room_id: string;
  user_id: string;
  role: ParticipantRole;
  is_banned: boolean;
  joined_at: string;
}

export interface HandRaiseRequest {
  room_id: string;
  user_id: string;
  status: 'pending' | 'approved' | 'denied' | 'lowered';
  updated_at: string;
}

export interface ChatMessage {
  message_id: string;
  room_id: string;
  seq: number;
  sender_user_id: string;
  sender_name: string;
  content: string;
  is_deleted: boolean;
  created_at: string;
}

export interface RoomFile {
  file_id: string;
  room_id: string;
  filename: string;
  content_type: string;
  size_bytes: number;
  status: string;
  created_at: string;
}

export interface MediaNode {
  node_id: string;
  region: string;
  cpu_utilization_pct: number;
  network_egress_bps: number;
  nic_capacity_bps: number;
  active_rooms: number;
  active_participants: number;
  health_status: 'healthy' | 'degraded' | 'draining' | 'unhealthy';
}
