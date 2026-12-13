# Contributing to Roomly

## 1. Engineering Standards

- All code, comments, identifiers, logs, and documentation must be written in English.
- Keep functions small, cohesive, and well-tested; avoid speculative abstractions.
- Never bypass database schema ownership boundaries.
- Never commit secrets, `.env` files, or failing tests.

## 2. Commit Convention (Conventional Commits)

Use `.gitmessage` and follow Conventional Commits:
- `feat(<scope>): ...` — New feature
- `fix(<scope>): ...` — Bug fix
- `docs(<scope>): ...` — Documentation or ADR updates
- `perf(<scope>): ...` — Measured performance improvement
- `refactor(<scope>): ...` — Internal restructuring without behavior change
- `test(<scope>): ...` — Adding or fixing tests
- `build(<scope>): ...` — Build, Docker, or dependency updates
- `ci(<scope>): ...` — CI workflow updates

Common scopes: `identity`, `user`, `org`, `room`, `scheduler`, `media`, `chat`, `storage`, `notification`, `analytics`, `frontend`, `infra`, `architecture`.

## 3. Pre-Commit Checklist

1. Format & lint (`cargo fmt`, `cargo clippy`, `gofmt`, `go vet`, `pnpm lint`, `pnpm typecheck`).
2. Execute relevant unit and integration tests.
3. Update `docs/` if contracts, architecture, or ADRs changed.
4. Update `CHANGELOG.md` and `PROJECT_STATUS.md` at milestone completion.
