# Contributing

Please review [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md) and [docs/DEVELOPMENT_GUIDE.md](docs/DEVELOPMENT_GUIDE.md) before opening changes.

## Key Rules
1. Follow Conventional Commits (`.gitmessage` is configured as the local commit template).
2. Run formatting, linting, and tests before committing (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `gofmt`, `go vet`, `go test -race`, `pnpm typecheck`, `pnpm lint`, `pnpm test`).
3. Keep `docs/`, `CHANGELOG.md`, `TODO.md`, and `docs/PROJECT_STATUS.md` synchronized with code changes.
4. Never commit `.env` files or secrets, and never force-push or rewrite shared history.
