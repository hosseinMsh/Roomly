use crate::models::{
    FileRecord, FileStatus, PresignUploadInput, PresignedUploadResponse, RecordingRecord,
    RecordingStatus,
};
use crate::repo::StorageRepository;
use crate::s3::presign_s3_url;
use chrono::{Duration, Utc};
use roomly_common::{AppConfig, AppError, AppResult};
use std::sync::Arc;
use uuid::Uuid;

const MAX_SINGLE_UPLOAD_BYTES: i64 = 100 * 1024 * 1024;
const ALLOWED_MIME_TYPES: &[&str] = &[
    "application/pdf",
    "text/plain",
    "image/png",
    "image/jpeg",
    "image/webp",
    "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/zip",
];

pub struct StorageAppService {
    repo: Arc<dyn StorageRepository>,
    config: AppConfig,
}

impl StorageAppService {
    pub fn new(repo: Arc<dyn StorageRepository>, config: AppConfig) -> Self {
        Self { repo, config }
    }

    pub async fn presign_upload(
        &self,
        input: PresignUploadInput,
    ) -> AppResult<PresignedUploadResponse> {
        if input.size_bytes <= 0 || input.size_bytes > MAX_SINGLE_UPLOAD_BYTES {
            return Err(AppError::bad_request(
                "INVALID_FILE_SIZE",
                "File size must be between 1 byte and 100 MiB.",
            ));
        }

        if !ALLOWED_MIME_TYPES.contains(&input.content_type.as_str()) {
            return Err(AppError::bad_request(
                "UNSUPPORTED_MIME_TYPE",
                "File content type is not allowed.",
            ));
        }

        let safe_name = sanitize_filename(&input.filename)?;
        let used = self.repo.org_used_bytes(input.org_id).await?;
        if used + input.size_bytes > input.org_quota_bytes {
            return Err(AppError::forbidden(
                "ORG_STORAGE_QUOTA_EXCEEDED",
                "Organization storage quota exceeded.",
            ));
        }

        let file_id = Uuid::now_v7();
        let object_key = format!(
            "orgs/{}/rooms/{}/files/{}/{}",
            input.org_id, input.room_id, file_id, safe_name
        );

        let file = FileRecord {
            file_id,
            org_id: input.org_id,
            room_id: input.room_id,
            uploader_user_id: input.uploader_user_id,
            filename: safe_name,
            content_type: input.content_type,
            size_bytes: input.size_bytes,
            object_key: object_key.clone(),
            status: FileStatus::Pending,
            created_at: Utc::now(),
        };

        self.repo.insert_file(file.clone()).await?;

        let expires_in_secs = 300;
        let upload_url = presign_s3_url(
            "PUT",
            &self.config.s3_endpoint,
            &self.config.s3_region,
            &self.config.s3_bucket_files,
            &object_key,
            &self.config.s3_access_key,
            &self.config.s3_secret_key,
            expires_in_secs,
            Utc::now(),
        );

        Ok(PresignedUploadResponse {
            file,
            upload_url,
            expires_in_secs,
        })
    }

    pub async fn complete_upload(&self, room_id: Uuid, file_id: Uuid) -> AppResult<FileRecord> {
        let existing = self
            .repo
            .get_file(file_id)
            .await?
            .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND", "File not found."))?;
        if existing.room_id != room_id {
            return Err(AppError::not_found("FILE_NOT_FOUND", "File not found."));
        }
        self.repo
            .mark_file_available(file_id)
            .await?
            .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND", "File not found."))
    }

    pub async fn list_room_files(&self, room_id: Uuid) -> AppResult<Vec<FileRecord>> {
        self.repo.list_room_files(room_id).await
    }

    pub async fn presign_download(&self, room_id: Uuid, file_id: Uuid) -> AppResult<String> {
        let file = self
            .repo
            .get_file(file_id)
            .await?
            .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND", "File not found."))?;
        if file.room_id != room_id || file.status != FileStatus::Available {
            return Err(AppError::not_found("FILE_NOT_FOUND", "File not available."));
        }
        Ok(presign_s3_url(
            "GET",
            &self.config.s3_endpoint,
            &self.config.s3_region,
            &self.config.s3_bucket_files,
            &file.object_key,
            &self.config.s3_access_key,
            &self.config.s3_secret_key,
            300,
            Utc::now(),
        ))
    }

    pub async fn start_recording(&self, org_id: Uuid, room_id: Uuid) -> AppResult<RecordingRecord> {
        let rec = RecordingRecord {
            recording_id: Uuid::now_v7(),
            org_id,
            room_id,
            egress_id: Some(format!("egress-{}", Uuid::now_v7().simple())),
            object_key: None,
            status: RecordingStatus::Recording,
            duration_secs: 0,
            size_bytes: 0,
            expires_at: None,
            created_at: Utc::now(),
            completed_at: None,
        };
        self.repo.insert_recording(rec.clone()).await?;
        Ok(rec)
    }

    pub async fn complete_recording(
        &self,
        recording_id: Uuid,
        duration_secs: i64,
        size_bytes: i64,
        retention_days: i64,
    ) -> AppResult<RecordingRecord> {
        let mut rec = self
            .repo
            .get_recording(recording_id)
            .await?
            .ok_or_else(|| AppError::not_found("RECORDING_NOT_FOUND", "Recording not found."))?;
        let now = Utc::now();
        rec.status = RecordingStatus::Completed;
        rec.duration_secs = duration_secs.max(0);
        rec.size_bytes = size_bytes.max(0);
        rec.object_key = Some(format!(
            "orgs/{}/rooms/{}/recordings/{}.mp4",
            rec.org_id, rec.room_id, rec.recording_id
        ));
        rec.completed_at = Some(now);
        rec.expires_at = Some(now + Duration::days(retention_days.max(1)));
        self.repo.update_recording(rec).await
    }

    pub async fn list_room_recordings(&self, room_id: Uuid) -> AppResult<Vec<RecordingRecord>> {
        self.repo.list_room_recordings(room_id).await
    }

    pub async fn run_retention_cleanup(&self) -> AppResult<u64> {
        self.repo.expire_recordings_before(Utc::now()).await
    }
}

fn sanitize_filename(raw: &str) -> AppResult<String> {
    let base = raw
        .trim()
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .replace("..", "");
    if base.is_empty() || base.len() > 160 {
        return Err(AppError::bad_request(
            "INVALID_FILENAME",
            "Filename must be valid and under 160 characters.",
        ));
    }
    Ok(base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::InMemoryStorageRepo;

    #[tokio::test]
    async fn presign_validates_mime_quota_and_retention() {
        let svc = StorageAppService::new(
            Arc::new(InMemoryStorageRepo::new()),
            AppConfig::for_testing(),
        );
        let org = Uuid::now_v7();
        let room = Uuid::now_v7();
        let user = Uuid::now_v7();

        // Unsupported MIME rejected
        let err = svc
            .presign_upload(PresignUploadInput {
                org_id: org,
                room_id: room,
                uploader_user_id: user,
                filename: "evil.exe".into(),
                content_type: "application/x-msdownload".into(),
                size_bytes: 1024,
                org_quota_bytes: 10_000_000,
            })
            .await
            .unwrap_err();
        assert_eq!(err.error_code(), "UNSUPPORTED_MIME_TYPE");

        // Valid PDF presigned
        let resp = svc
            .presign_upload(PresignUploadInput {
                org_id: org,
                room_id: room,
                uploader_user_id: user,
                filename: "../../slides.pdf".into(),
                content_type: "application/pdf".into(),
                size_bytes: 5000,
                org_quota_bytes: 10_000,
            })
            .await
            .unwrap();
        assert_eq!(resp.file.filename, "slides.pdf");
        assert!(resp.upload_url.contains("X-Amz-Signature="));

        svc.complete_upload(room, resp.file.file_id).await.unwrap();
        let dl = svc.presign_download(room, resp.file.file_id).await.unwrap();
        assert!(dl.contains("X-Amz-Signature="));

        // Recording lifecycle + retention
        let rec = svc.start_recording(org, room).await.unwrap();
        let done = svc
            .complete_recording(rec.recording_id, 120, 4_000_000, 30)
            .await
            .unwrap();
        assert_eq!(done.status, RecordingStatus::Completed);
        assert!(done.object_key.is_some());
    }
}
