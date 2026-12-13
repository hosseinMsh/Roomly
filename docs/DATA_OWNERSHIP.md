# Data Ownership Matrix

Roomly strictly forbids cross-service SQL joins or direct table writes across bounded contexts.

| Data Entity | Owner Service | Read Access by Other Services | Mutation Path |
| :--- | :--- | :--- | :--- |
| User credentials & sessions | `identity` | Never read directly; verified via JWT or `IdentityService.VerifyToken` gRPC | Only `identity` |
| User profile (name, locale, avatar) | `user` | Via `UserService.GetProfile` / batch gRPC or cached snapshot | Only `user` |
| Organization & org roles | `organization` | Via `OrganizationService.CheckMembership` gRPC | Only `organization` |
| Room metadata, roles, hand-raises | `room` | Via `RoomService.AuthorizeJoin` gRPC | Only `room` |
| Media Node capacity & placements | `scheduler` | Via `SchedulerService.AllocateRoom` gRPC | Only `scheduler` |
| LiveKit room state & media tokens | `media-control` | Via `MediaControlService` gRPC | Only `media-control` |
| Chat messages & room sequences | `chat` | Via `ChatService` WebSocket / HTTP history endpoint | Only `chat` |
| File metadata & recording jobs | `storage` | Via `StorageService` gRPC / presigned URLs | Only `storage` |
| Notifications | `notification` | Event-driven via NATS JetStream | Only `notification` |
| Analytics & attendance | `analytics` | Event-driven via NATS JetStream | Only `analytics` |

## Enforcement Rules
1. Foreign keys across schemas are **prohibited**; services store opaque `UUID` references (`org_id`, `user_id`, `room_id`) and validate existence via gRPC or signed claims.
2. Each service connects with least-privilege DB credentials in production scoped to its own schema (`SET search_path TO <schema>`).
3. Code review and integration tests reject any SQL query referencing another service's schema.
