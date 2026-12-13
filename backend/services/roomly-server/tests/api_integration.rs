use futures::{SinkExt, StreamExt};
use roomly_common::AppConfig;
use roomly_proto::scheduler::v1::{
    RegisterNodeRequest, scheduler_service_client::SchedulerServiceClient,
};
use roomly_server::{AppState, build_router, grpc::build_grpc_router};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage};

async fn spawn_http_server(state: std::sync::Arc<AppState>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = build_router(state);
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn end_to_end_classroom_chat_storage_and_grpc() {
    let state = AppState::in_memory(AppConfig::for_testing());

    // Start real gRPC server and register a Media Node over Tonic gRPC!
    let grpc_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let grpc_addr = grpc_listener.local_addr().unwrap();
    let incoming = tokio_stream::wrappers::TcpListenerStream::new(grpc_listener);
    let grpc_state = state.clone();
    tokio::spawn(async move {
        build_grpc_router(grpc_state)
            .serve_with_incoming(incoming)
            .await
            .unwrap();
    });

    let mut grpc_client = SchedulerServiceClient::connect(format!("http://{grpc_addr}"))
        .await
        .unwrap();
    let reg_res = grpc_client
        .register_node(RegisterNodeRequest {
            node_id: "media-grpc-1".into(),
            region: "eu-central".into(),
            ws_url: "ws://localhost:7880".into(),
            api_url: "http://localhost:7880".into(),
            nic_capacity_bps: 10_000_000_000,
            memory_total_bytes: 32_000_000_000,
            cpu_cores: 16,
        })
        .await
        .unwrap()
        .into_inner();
    assert!(reg_res.accepted);

    let base = spawn_http_server(state.clone()).await;
    let client = reqwest::Client::new();

    // 1. Register Teacher & Student
    let teacher_res: Value = client
        .post(format!("{base}/api/v1/auth/register"))
        .json(&json!({
            "email": "teacher@sharif.edu",
            "password": "TeacherPassword123!",
            "display_name": "Prof. Reza",
            "locale": "fa"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let teacher_jwt = teacher_res["access_token"].as_str().unwrap().to_string();

    let student_res: Value = client
        .post(format!("{base}/api/v1/auth/register"))
        .json(&json!({
            "email": "student@sharif.edu",
            "password": "StudentPassword123!",
            "display_name": "Sara",
            "locale": "en"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let student_jwt = student_res["access_token"].as_str().unwrap().to_string();
    let student_id = student_res["user"]["user_id"].as_str().unwrap().to_string();

    // 2. Teacher lists orgs & adds student to organization
    let orgs: Vec<Value> = client
        .get(format!("{base}/api/v1/organizations"))
        .bearer_auth(&teacher_jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let org_id = orgs[0]["org_id"].as_str().unwrap();

    let add_status = client
        .post(format!("{base}/api/v1/organizations/{org_id}/members"))
        .bearer_auth(&teacher_jwt)
        .json(&json!({ "user_id": student_id, "role": "member" }))
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(add_status, 201);

    // 3. Create Large Classroom & Start Room (Scheduler allocates media-grpc-1)
    let room: Value = client
        .post(format!("{base}/api/v1/organizations/{org_id}/rooms"))
        .bearer_auth(&teacher_jwt)
        .json(&json!({
            "title": "Operating Systems",
            "mode": "large_classroom",
            "max_participants": 200
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let room_id = room["room_id"].as_str().unwrap();

    let started: Value = client
        .post(format!("{base}/api/v1/rooms/{room_id}/start"))
        .bearer_auth(&teacher_jwt)
        .json(&json!({ "preferred_region": "eu-central" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(started["status"], "live");
    assert_eq!(started["assigned_node_id"], "media-grpc-1");

    // 4. Student joins -> receive-only; Teacher approves hand raise -> Student promoted
    let student_join: Value = client
        .post(format!("{base}/api/v1/rooms/{room_id}/join"))
        .bearer_auth(&student_jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(student_join["can_publish"], false);
    assert!(student_join["media"]["token"].as_str().is_some());

    client
        .post(format!("{base}/api/v1/rooms/{room_id}/hand-raise"))
        .bearer_auth(&student_jwt)
        .json(&json!({ "raise": true }))
        .send()
        .await
        .unwrap();

    let hr_res: Value = client
        .post(format!(
            "{base}/api/v1/rooms/{room_id}/hand-raise/{student_id}/resolve"
        ))
        .bearer_auth(&teacher_jwt)
        .json(&json!({ "approve": true }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(hr_res["status"], "approved");

    // 5. Persistent Chat over WebSocket + REST history replay
    let ws_base = base.replace("http://", "ws://");
    let ws_url = format!("{ws_base}/ws/v1/rooms/{room_id}/chat?token={student_jwt}");
    let (mut ws_stream, _) = connect_async(ws_url).await.unwrap();

    ws_stream
        .send(WsMessage::Text(
            json!({
                "type": "send",
                "content": "Hello Professor!",
                "client_msg_id": "c-1"
            })
            .to_string()
            .into(),
        ))
        .await
        .unwrap();

    // Receive broadcast or ack
    let mut saw_ack = false;
    for _ in 0..3 {
        if let Some(Ok(WsMessage::Text(txt))) = ws_stream.next().await {
            let v: Value = serde_json::from_str(&txt).unwrap();
            if v["type"] == "ack" && v["seq"] == 1 {
                saw_ack = true;
                break;
            }
        }
    }
    assert!(saw_ack);

    let history: Vec<Value> = client
        .get(format!(
            "{base}/api/v1/rooms/{room_id}/messages?after_seq=0"
        ))
        .bearer_auth(&teacher_jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0]["content"], "Hello Professor!");

    // 6. Presigned S3 upload & metrics check
    let presign: Value = client
        .post(format!(
            "{base}/api/v1/rooms/{room_id}/files/presign-upload"
        ))
        .bearer_auth(&teacher_jwt)
        .json(&json!({
            "filename": "syllabus.pdf",
            "content_type": "application/pdf",
            "size_bytes": 4096
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        presign["upload_url"]
            .as_str()
            .unwrap()
            .contains("X-Amz-Signature=")
    );

    let metrics = client
        .get(format!("{base}/metrics"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(metrics.contains("roomly_scheduler_allocations_total 1"));
    assert!(metrics.contains("roomly_chat_messages_persisted_total 1"));
}
