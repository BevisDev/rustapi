# syntax=docker/dockerfile:1

FROM rust:1.95-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/rustapi /usr/local/bin/rustapi

EXPOSE 8080

# Port/readiness follow runtime env (e.g. docker run -e SERVER_PORT=3000).
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD sh -c 'curl -fsS "http://127.0.0.1:${SERVER_PORT:-8080}/ping" >/dev/null || exit 1'

ENTRYPOINT ["/usr/local/bin/rustapi"]
