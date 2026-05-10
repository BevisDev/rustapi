# Conventions

This document describes naming, module layout, and HTTP API design rules for this repository.

## Rust code

- **Modules and files**: directory and file names use `snake_case` (`api_request.rs`, not `api-request.rs`).
- **Types**: `UpperCamelCase` for structs and enums (`AppConfig`, `AppError`).
- **Functions and variables**: `snake_case` (`build_router`, `app_config`).
- **Constants**: `SCREAMING_SNAKE_CASE` for true constants; config field names follow `envy` / env mapping (e.g. `SERVER_PORT` in the environment).
- **Crate root (`main.rs`)**: only declares top-level modules (`app`, `routers`, `infras`). Submodules are declared in the owning parent (e.g. `src/app/mod.rs`).

## Crate layout

| Path | Responsibility |
|------|------------------|
| `src/app/` | Shared API types, errors, middleware, utils, and `server.rs` (process bootstrap + `axum::serve`). |
| `src/routers/` | HTTP routing only: combine `Router`s, no business rules beyond HTTP shape. |
| `src/infras/` | Config, external systems wiring (DB clients, etc.). |

Add new route groups as `routers/<feature>.rs`, expose `pub fn router() -> Router`, and `merge` them in `routers/mod.rs`.

## HTTP API design

- **Paths**: lowercase with hyphens or nested segments (`/api/v1/users`, `/health/ping`). Prefer **no trailing slash** consistency.
- **Methods**: use semantics (`GET` read, `POST` create, `PUT`/`PATCH` update, `DELETE` delete).
- **Success responses**: use the JSON envelope `ApiResponse<T>` (`success`, optional `message`, optional `data`). Payload fields use **camelCase** in JSON (`rename_all = "camelCase"` on DTOs).
- **Request bodies** (when added): prefer `ApiRequest<T>` or explicit per-endpoint DTOs under `app/models` or feature modules.
- **Errors**:
  - Handlers return `Result<impl IntoResponse, AppError>` where possible so status and body stay consistent.
  - Unknown routes hit the global **fallback** handler (JSON error body).
- **Versioning**: when the API grows, nest under `/api/v1/...` via `Router::nest("/api/v1", ...)`.

## Git

- Commit `.env.example` (or documented env list) if you add one; do **not** commit real `.env` files with secrets (they are listed in `.gitignore`).
