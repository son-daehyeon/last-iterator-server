# ==============================================================================
# Stage 1: Builder
# ==============================================================================
FROM rust:1-slim AS builder

RUN useradd -m -u 1001 builder && \
    apt-get update && \
    apt-get install -y --no-install-recommends \
        pkg-config \
        libssl-dev \
        libpq-dev \
        curl \
        && rm -rf /var/lib/apt/lists/*

WORKDIR /app
RUN chown -R builder:builder /app

COPY --chown=builder:builder Cargo.toml Cargo.lock ./
COPY --chown=builder:builder migration/Cargo.toml ./migration/

RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    mkdir -p migration/src && \
    echo "fn main() {}" > migration/src/main.rs && \
    echo "pub fn dummy() {}" > migration/src/lib.rs

USER builder
RUN cargo build --release

USER root
RUN rm -rf src migration/src target/release/.fingerprint/server-* target/release/.fingerprint/migration-*

USER builder
COPY --chown=builder:builder . .

RUN cargo build --release --bin server

# ==============================================================================
# Stage 2: Runtime
# ==============================================================================
FROM debian:bookworm-slim

RUN useradd -m -u 1001 -s /bin/sh appuser && \
    apt-get update && \
    apt-get install -y --no-install-recommends \
        ca-certificates \
        libssl3 \
        libpq5 \
        tzdata && \
    rm -rf /var/lib/apt/lists/* && \
    find / -perm /6000 -type f -exec chmod a-s {} \; 2>/dev/null || true

WORKDIR /app

COPY --from=builder --chown=appuser:appuser /app/target/release/server /app/server

RUN chmod 500 /app/server

USER appuser

ENV RUST_LOG=info \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=3000

EXPOSE 3000

CMD ["/app/server"]
