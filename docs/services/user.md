# Service Specification: User (`user`)

- **Plane**: Control Plane (Rust)
- **Owns Schema**: `users` (`profiles`)
- **Responsibilities**:
  - Maintain user display name, email mirror (for directory display), avatar object key, preferred locale (`en` | `fa`), and IANA timezone.
  - Provide batch profile lookup for room participant lists and chat message hydration.
- **Boundaries & Dependencies**:
  - Consumes `identity.user_registered.v1` or synchronous gRPC creation from Identity.
  - Never handles credentials, passwords, or JWT signing.
- **Security & Testing**:
  - Input length/character validation on display name and valid IANA timezone / locale allowlist (`en`, `fa`).
  - Required tests: profile creation, partial profile updates, batch lookup, invalid locale rejection.
- **Extension Points**: Custom user badges, academic IDs, presence status messages.
