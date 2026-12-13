-- Roomly Initial Database Schema (Schema-per-Service Ownership)

CREATE SCHEMA IF NOT EXISTS identity;
CREATE SCHEMA IF NOT EXISTS users;
CREATE SCHEMA IF NOT EXISTS orgs;
CREATE SCHEMA IF NOT EXISTS rooms;
CREATE SCHEMA IF NOT EXISTS scheduler;
CREATE SCHEMA IF NOT EXISTS media_control;
CREATE SCHEMA IF NOT EXISTS chat;
CREATE SCHEMA IF NOT EXISTS storage;
CREATE SCHEMA IF NOT EXISTS notifications;
CREATE SCHEMA IF NOT EXISTS analytics;

-- 1. Identity Schema
CREATE TABLE IF NOT EXISTS identity.credentials (
    user_id UUID PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS identity.sessions (
    session_id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES identity.credentials(user_id) ON DELETE CASCADE,
    user_agent TEXT,
    ip_address TEXT,
    revoked_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_seen_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_identity_sessions_user ON identity.sessions(user_id);

CREATE TABLE IF NOT EXISTS identity.refresh_tokens (
    token_id UUID PRIMARY KEY,
    family_id UUID NOT NULL,
    session_id UUID NOT NULL REFERENCES identity.sessions(session_id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES identity.credentials(user_id) ON DELETE CASCADE,
    token_hash TEXT NOT NULL UNIQUE,
    replaced_by_id UUID,
    revoked_at TIMESTAMPTZ,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_identity_rt_family ON identity.refresh_tokens(family_id);

CREATE TABLE IF NOT EXISTS identity.audit_logs (
    id BIGSERIAL PRIMARY KEY,
    user_id UUID,
    event_type TEXT NOT NULL,
    ip_address TEXT,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 2. Users Schema
CREATE TABLE IF NOT EXISTS users.profiles (
    user_id UUID PRIMARY KEY,
    email TEXT NOT NULL,
    display_name TEXT NOT NULL,
    avatar_key TEXT,
    locale TEXT NOT NULL DEFAULT 'en',
    timezone TEXT NOT NULL DEFAULT 'UTC',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 3. Organizations Schema
CREATE TABLE IF NOT EXISTS orgs.organizations (
    org_id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    storage_quota_bytes BIGINT NOT NULL DEFAULT 10737418240,
    recording_retention_days INT NOT NULL DEFAULT 30,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS orgs.memberships (
    org_id UUID NOT NULL REFERENCES orgs.organizations(org_id) ON DELETE CASCADE,
    user_id UUID NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('owner', 'admin', 'member')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (org_id, user_id)
);

-- 4. Rooms Schema
CREATE TABLE IF NOT EXISTS rooms.rooms (
    room_id UUID PRIMARY KEY,
    org_id UUID NOT NULL,
    host_user_id UUID NOT NULL,
    title TEXT NOT NULL,
    mode TEXT NOT NULL CHECK (mode IN ('interactive_meeting', 'large_classroom', 'webinar')),
    status TEXT NOT NULL CHECK (status IN ('scheduled', 'live', 'ended', 'cancelled')),
    assigned_node_id TEXT,
    max_participants INT NOT NULL DEFAULT 100,
    chat_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    recording_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    scheduled_start_at TIMESTAMPTZ,
    started_at TIMESTAMPTZ,
    ended_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_rooms_org_status ON rooms.rooms(org_id, status);

CREATE TABLE IF NOT EXISTS rooms.room_participants (
    room_id UUID NOT NULL REFERENCES rooms.rooms(room_id) ON DELETE CASCADE,
    user_id UUID NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('host', 'co_host', 'teacher', 'presenter', 'student', 'viewer')),
    is_banned BOOLEAN NOT NULL DEFAULT FALSE,
    joined_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (room_id, user_id)
);

CREATE TABLE IF NOT EXISTS rooms.room_invitations (
    invite_id UUID PRIMARY KEY,
    room_id UUID NOT NULL REFERENCES rooms.rooms(room_id) ON DELETE CASCADE,
    token_hash TEXT NOT NULL UNIQUE,
    role TEXT NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    max_uses INT NOT NULL DEFAULT 1,
    uses INT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS rooms.hand_raises (
    room_id UUID NOT NULL REFERENCES rooms.rooms(room_id) ON DELETE CASCADE,
    user_id UUID NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('pending', 'approved', 'denied', 'lowered')),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (room_id, user_id)
);

-- 5. Scheduler Schema
CREATE TABLE IF NOT EXISTS scheduler.media_nodes (
    node_id TEXT PRIMARY KEY,
    region TEXT NOT NULL,
    ws_url TEXT NOT NULL,
    api_url TEXT NOT NULL,
    nic_capacity_bps BIGINT NOT NULL,
    memory_total_bytes BIGINT NOT NULL,
    cpu_cores INT NOT NULL,
    cpu_utilization_pct DOUBLE PRECISION NOT NULL DEFAULT 0,
    memory_used_bytes BIGINT NOT NULL DEFAULT 0,
    network_ingress_bps BIGINT NOT NULL DEFAULT 0,
    network_egress_bps BIGINT NOT NULL DEFAULT 0,
    active_rooms INT NOT NULL DEFAULT 0,
    active_participants INT NOT NULL DEFAULT 0,
    published_tracks INT NOT NULL DEFAULT 0,
    subscribed_tracks INT NOT NULL DEFAULT 0,
    packet_loss_pct DOUBLE PRECISION NOT NULL DEFAULT 0,
    jitter_ms DOUBLE PRECISION NOT NULL DEFAULT 0,
    media_latency_ms DOUBLE PRECISION NOT NULL DEFAULT 0,
    health_status TEXT NOT NULL CHECK (health_status IN ('healthy', 'degraded', 'draining', 'unhealthy')),
    last_heartbeat_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    registered_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS scheduler.allocation_decisions (
    decision_id UUID PRIMARY KEY,
    room_id UUID NOT NULL,
    node_id TEXT NOT NULL,
    mode TEXT NOT NULL,
    expected_participants INT NOT NULL,
    score DOUBLE PRECISION NOT NULL,
    reason TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 6. Chat Schema
CREATE TABLE IF NOT EXISTS chat.room_sequences (
    room_id UUID PRIMARY KEY,
    last_seq BIGINT NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS chat.messages (
    message_id UUID PRIMARY KEY,
    room_id UUID NOT NULL,
    seq BIGINT NOT NULL,
    sender_user_id UUID NOT NULL,
    sender_name TEXT NOT NULL,
    content TEXT NOT NULL,
    is_deleted BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (room_id, seq)
);
CREATE INDEX IF NOT EXISTS idx_chat_messages_room_seq ON chat.messages(room_id, seq);

-- 7. Storage Schema
CREATE TABLE IF NOT EXISTS storage.files (
    file_id UUID PRIMARY KEY,
    org_id UUID NOT NULL,
    room_id UUID NOT NULL,
    uploader_user_id UUID NOT NULL,
    filename TEXT NOT NULL,
    content_type TEXT NOT NULL,
    size_bytes BIGINT NOT NULL,
    object_key TEXT NOT NULL UNIQUE,
    status TEXT NOT NULL CHECK (status IN ('pending', 'available', 'deleted')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_storage_files_room ON storage.files(room_id);

CREATE TABLE IF NOT EXISTS storage.recordings (
    recording_id UUID PRIMARY KEY,
    org_id UUID NOT NULL,
    room_id UUID NOT NULL,
    egress_id TEXT,
    object_key TEXT,
    status TEXT NOT NULL CHECK (status IN ('starting', 'recording', 'completed', 'failed', 'expired')),
    duration_secs BIGINT NOT NULL DEFAULT 0,
    size_bytes BIGINT NOT NULL DEFAULT 0,
    expires_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ
);

-- 8. Outbox Events (for transactional NATS JetStream relay)
CREATE TABLE IF NOT EXISTS public.outbox_events (
    event_id UUID PRIMARY KEY,
    aggregate_type TEXT NOT NULL,
    aggregate_id TEXT NOT NULL,
    subject TEXT NOT NULL,
    payload JSONB NOT NULL,
    published_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_outbox_unpublished ON public.outbox_events(created_at) WHERE published_at IS NULL;
