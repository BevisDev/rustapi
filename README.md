# rustapi

Minimal Rust HTTP API template using **Axum** and **Tokio**, structured configuration, JSON envelopes, middleware, and a Docker image suitable for production-style deployments.

## Libraries

| Crate | Role |
|-------|------|
| [**axum**](https://docs.rs/axum) | Async web framework: routing, extractors, `IntoResponse`. |
| [**tokio**](https://docs.rs/tokio) | Async runtime (TCP listener, `async`/`.await`). |
| [**tower-http**](https://docs.rs/tower-http) | HTTP middleware: request logging (`TraceLayer`), request timeouts. |
| [**tracing**](https://docs.rs/tracing) + [**tracing-subscriber**](https://docs.rs/tracing-subscriber) | Structured logging; levels/filter via `RUST_LOG`. |
| [**serde**](https://docs.rs/serde) + [**serde_json**](https://docs.rs/serde_json) | Serialize/deserialize JSON and API DTOs. |
| [**envy**](https://docs.rs/envy) | Map environment variables into strongly typed config structs. |
| [**dotenvy**](https://docs.rs/dotenvy) | Optional local `.env` loading during development (see `Config::new`). |
| [**thiserror**](https://docs.rs/thiserror) | Derive `std::error::Error` for `AppError` and consistent HTTP error bodies. |

## Layout

- **`main.rs`** — crate root only: `mod app`, `mod routers`, `mod infras`, tracing bootstrap, `main`.
- **`app/`** — domain helpers: `models`, `error`, `middleware`, `utils`, plus **`server.rs`** (`App::new`, `App::run`).
- **`routers/`** — Axum route tables only (`mod.rs` composes sub-routers such as `ping`).
- **`infras/`** — infrastructure config loading (`env` → structs).

See **`CONVENTIONS.md`** for naming and API design rules.

## Configuration

All settings are read from the process environment (see `src/infras/config/app_config.rs`):

- `APP_ENV`, `SERVER_HOST`, `SERVER_PORT`
- `DB_HOST`, `DB_PORT`, `DB_NAME`, `DB_USER`, `DB_PASSWORD`

Optional: `RUST_LOG` (e.g. `rustapi=info,tower_http=info`).

## Run locally

```bash
export APP_ENV=dev
export SERVER_HOST=127.0.0.1
export SERVER_PORT=8080
export DB_HOST=localhost
export DB_PORT=5432
export DB_NAME=rustapi
export DB_USER=postgres
export DB_PASSWORD=postgres

cargo run
```

## Endpoints

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/ping` | Liveness/health; returns `ApiResponse<PingData>`. |

```bash
curl -s "http://127.0.0.1:${SERVER_PORT:-8080}/ping"
```

## Docker

The image does **not** embed `ENV` defaults; pass variables at deploy time.

```bash
docker build -t rustapi .
docker run --rm \
  -p 8080:8080 \
  -e APP_ENV=production \
  -e SERVER_HOST=0.0.0.0 \
  -e SERVER_PORT=8080 \
  -e DB_HOST=host.docker.internal \
  -e DB_PORT=5432 \
  -e DB_NAME=rustapi \
  -e DB_USER=postgres \
  -e DB_PASSWORD=secret \
  rustapi
```

`HEALTHCHECK` calls `GET /ping` on `127.0.0.1:${SERVER_PORT:-8080}`.

## Docs

- **`CONVENTIONS.md`** — Rust naming, module layout, REST/JSON envelope conventions.
