# Multi-stage production Dockerfile for twinder
FROM rust:1-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    fontconfig \
    fonts-dejavu-core \
    fonts-liberation2 \
    && fc-cache -f \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app

COPY --from=builder /app/target/release/twinder /usr/local/bin/twinder
COPY web ./web

ENV HOST=0.0.0.0
ENV PORT=3000
ENV TWINDER_DB_PATH=/app/data/twinder.db

VOLUME ["/app/data"]
EXPOSE 3000

CMD ["twinder"]
