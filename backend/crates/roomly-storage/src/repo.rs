use crate::models::{FileRecord, FileStatus, RecordingRecord, RecordingStatus};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use roomly_common::{AppError, AppResult};
use sqlx::{PgPool, Row};
use std::collections::HashMap;
use tokio::sync::RwLock;
use uuid::Uuid;

#[async_trait]
pub trait StorageRepository: Send + Sync {
    async fn insert_file(&self, file: FileRecord) -> AppResult<()>;
    async fn get_file(&self, file_id: Uuid) -> AppResult<Option<FileRecord>>;
    async fn mark_file_available(&self, file_id: Uuid) -> AppResult<Option<FileRecord>>;
    async fn list_room_files(&self, room_id: Uuid) -> AppResult<Vec<FileRecord>>;
    async fn org_used_bytes(&self, org_id: Uuid) -> AppResult<i64>;

    async fn insert_recording(&self, rec: RecordingRecord) -> AppResult<()>;
    async fn get_recording(&self, recording_id: Uuid) -> AppResult<Option<RecordingRecord>>;
    async fn update_recording(&self, rec: RecordingRecord) -> AppResult<RecordingRecord>;
    async fn list_room_recordings(&self, room_id: Uuid) -> AppResult<Vec<RecordingRecord>>;
    async fn expire_recordings_before(&self, now: DateTime<Utc>) -> AppResult<u64>;
}

#[derive(Default)]
struct MemoryStorageState {
    files: HashMap<Uuid, FileRecord>,
    recordings: HashMap<Uuid, RecordingRecord>,
}

#[derive(Default)]
pub struct InMemoryStorageRepo {
    state: RwLock<MemoryStorageState>,
}

impl InMemoryStorageRepo {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl StorageRepository for InMemoryStorageRepo {
    async fn insert_file(&self, file: FileRecord) -> AppResult<()> {
        self.state.write().await.files.insert(file.file_id, file);
        Ok(())
    }

    async fn get_file(&self, file_id: Uuid) -> AppResult<Option<FileRecord>> {
        Ok(self.state.read().await.files.get(&file_id).cloned())
    }

    async fn mark_file_available(&self, file_id: Uuid) -> AppResult<Option<FileRecord>> {
        let mut guard = self.state.write().await;
        if let Some(file) = guard.files.get_mut(&file_id) {
            file.status = FileStatus::Available;
            return Ok(Some(file.clone()));
        }
        Ok(None)
    }

    async fn list_room_files(&self, room_id: Uuid) -> AppResult<Vec<FileRecord>> {
        let guard = self.state.read().await;
        let mut list: Vec<_> = guard
            .files
            .values()
            .filter(|f| f.room_id == room_id && f.status == FileStatus::Available)
            .cloned()
            .collect();
        list.sort_by_key(|f| std::cmp::Reverse(f.created_at));
        Ok(list)
    }

    async fn org_used_bytes(&self, org_id: Uuid) -> AppResult<i64> {
        let guard = self.state.read().await;
        Ok(guard
            .files
            .values()
            .filter(|f| f.org_id == org_id && f.status != FileStatus::Deleted)
            .map(|f| f.size_bytes)
            .sum())
    }

    async fn insert_recording(&self, rec: RecordingRecord) -> AppResult<()> {
        self.state
            .write()
            .await
            .recordings
            .insert(rec.recording_id, rec);
        Ok(())
    }

    async fn get_recording(&self, recording_id: Uuid) -> AppResult<Option<RecordingRecord>> {
        Ok(self
            .state
            .read()
            .await
            .recordings
            .get(&recording_id)
            .cloned())
    }

    async fn update_recording(&self, rec: RecordingRecord) -> AppResult<RecordingRecord> {
        self.state
            .write()
            .await
            .recordings
            .insert(rec.recording_id, rec.clone());
        Ok(rec)
    }

    async fn list_room_recordings(&self, room_id: Uuid) -> AppResult<Vec<RecordingRecord>> {
        let guard = self.state.read().await;
        let mut list: Vec<_> = guard
            .recordings
            .values()
            .filter(|r| r.room_id == room_id && r.status != RecordingStatus::Expired)
            .cloned()
            .collect();
        list.sort_by_key(|r| std::cmp::Reverse(r.created_at));
        Ok(list)
    }

    async fn expire_recordings_before(&self, now: DateTime<Utc>) -> AppResult<u64> {
        let mut guard = self.state.write().await;
        let mut count = 0u64;
        for rec in guard.recordings.values_mut() {
            if rec.status == RecordingStatus::Completed
                && let Some(exp) = rec.expires_at
                && exp <= now
            {
                rec.status = RecordingStatus::Expired;
                count += 1;
            }
        }
        Ok(count)
    }
}

pub struct PgStorageRepo {
    pool: PgPool,
}

impl PgStorageRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn map_sqlx(err: sqlx::Error) -> AppError {
    AppError::Internal(format!("storage database error: {err}"))
}

fn row_to_file(r: &sqlx::postgres::PgRow) -> AppResult<FileRecord> {
    let status_str: &str = r.get("status");
    Ok(FileRecord {
        file_id: r.get("file_id"),
        org_id: r.get("org_id"),
        room_id: r.get("room_id"),
        uploader_user_id: r.get("uploader_user_id"),
        filename: r.get("filename"),
        content_type: r.get("content_type"),
        size_bytes: r.get("size_bytes"),
        object_key: r.get("object_key"),
        status: FileStatus::parse(status_str)
            .ok_or_else(|| AppError::Internal("invalid file status".into()))?,
        created_at: r.get("created_at"),
    })
}

fn row_to_recording(r: &sqlx::postgres::PgRow) -> AppResult<RecordingRecord> {
    let status_str: &str = r.get("status");
    Ok(RecordingRecord {
        recording_id: r.get("recording_id"),
        org_id: r.get("org_id"),
        room_id: r.get("room_id"),
        egress_id: r.get("egress_id"),
        object_key: r.get("object_key"),
        status: RecordingStatus::parse(status_str)
            .ok_or_else(|| AppError::Internal("invalid recording status".into()))?,
        duration_secs: r.get("duration_secs"),
        size_bytes: r.get("size_bytes"),
        expires_at: r.get("expires_at"),
        created_at: r.get("created_at"),
        completed_at: r.get("completed_at"),
    })
}

#[async_trait]
impl StorageRepository for PgStorageRepo {
    async fn insert_file(&self, file: FileRecord) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO storage.files (file_id, org_id, room_id, uploader_user_id, filename, content_type, size_bytes, object_key, status, created_at) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)",
        )
        .bind(file.file_id)
        .bind(file.org_id)
        .bind(file.room_id)
        .bind(file.uploader_user_id)
        .bind(&file.filename)
        .bind(&file.content_type)
        .bind(file.size_bytes)
        .bind(&file.object_key)
        .bind(file.status.as_str())
        .bind(file.created_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn get_file(&self, file_id: Uuid) -> AppResult<Option<FileRecord>> {
        let row = sqlx::query("SELECT * FROM storage.files WHERE file_id = $1")
            .bind(file_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx)?;
        row.as_ref().map(row_to_file).transpose()
    }

    async fn mark_file_available(&self, file_id: Uuid) -> AppResult<Option<FileRecord>> {
        let row = sqlx::query(
            "UPDATE storage.files SET status = 'available' WHERE file_id = $1 RETURNING *",
        )
        .bind(file_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;
        row.as_ref().map(row_to_file).transpose()
    }

    async fn list_room_files(&self, room_id: Uuid) -> AppResult<Vec<FileRecord>> {
        let rows = sqlx::query(
            "SELECT * FROM storage.files WHERE room_id = $1 AND status = 'available' ORDER BY created_at DESC",
        )
        .bind(room_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;
        rows.iter().map(row_to_file).collect()
    }

    async fn org_used_bytes(&self, org_id: Uuid) -> AppResult<i64> {
        let row = sqlx::query(
            "SELECT COALESCE(SUM(size_bytes), 0)::BIGINT AS total FROM storage.files WHERE org_id = $1 AND status <> 'deleted'",
        )
        .bind(org_id)
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(row.get("total"))
    }

    async fn insert_recording(&self, rec: RecordingRecord) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO storage.recordings (recording_id, org_id, room_id, egress_id, object_key, status, duration_secs, size_bytes, expires_at, created_at, completed_at) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)",
        )
        .bind(rec.recording_id)
        .bind(rec.org_id)
        .bind(rec.room_id)
        .bind(&rec.egress_id)
        .bind(&rec.object_key)
        .bind(rec.status.as_str())
        .bind(rec.duration_secs)
        .bind(rec.size_bytes)
        .bind(rec.expires_at)
        .bind(rec.created_at)
        .bind(rec.completed_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn get_recording(&self, recording_id: Uuid) -> AppResult<Option<RecordingRecord>> {
        let row = sqlx::query("SELECT * FROM storage.recordings WHERE recording_id = $1")
            .bind(recording_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx)?;
        row.as_ref().map(row_to_recording).transpose()
    }

    async fn update_recording(&self, rec: RecordingRecord) -> AppResult<RecordingRecord> {
        sqlx::query(
            "UPDATE storage.recordings SET egress_id = $2, object_key = $3, status = $4, duration_secs = $5, size_bytes = $6, expires_at = $7, completed_at = $8 WHERE recording_id = $1",
        )
        .bind(rec.recording_id)
        .bind(&rec.egress_id)
        .bind(&rec.object_key)
        .bind(rec.status.as_str())
        .bind(rec.duration_secs)
        .bind(rec.size_bytes)
        .bind(rec.expires_at)
        .bind(rec.completed_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(rec)
    }

    async fn list_room_recordings(&self, room_id: Uuid) -> AppResult<Vec<RecordingRecord>> {
        let rows = sqlx::query(
            "SELECT * FROM storage.recordings WHERE room_id = $1 AND status <> 'expired' ORDER BY created_at DESC",
        )
        .bind(room_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;
        rows.iter().map(row_to_recording).collect()
    }

    async fn expire_recordings_before(&self, now: DateTime<Utc>) -> AppResult<u64> {
        let res = sqlx::query(
            "UPDATE storage.recordings SET status = 'expired' WHERE status = 'completed' AND expires_at IS NOT NULL AND expires_at <= $1",
        )
        .bind(now)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(res.rows_affected())
    }
}
