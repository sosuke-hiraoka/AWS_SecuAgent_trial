# Build stage
FROM rust:slim-bookworm AS builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    cmake \
    && rm -rf /var/lib/apt/lists/*

# Copy workspace files
COPY Cargo.toml Cargo.lock ./
COPY backend/app/Cargo.toml backend/app/
COPY backend/domain/Cargo.toml backend/domain/
COPY backend/infra/Cargo.toml backend/infra/

# Create dummy source files for dependency caching
RUN mkdir -p backend/app/src backend/domain/src backend/infra/src \
    && echo "fn main() {}" > backend/app/src/main.rs \
    && echo "" > backend/domain/src/lib.rs \
    && echo "" > backend/infra/src/lib.rs

# Build dependencies only
RUN cargo build --release --package app || true

# Copy actual source code
COPY backend/app/src backend/app/src
COPY backend/domain/src backend/domain/src
COPY backend/infra/src backend/infra/src
COPY backend/migrations backend/migrations

# Touch source files to force rebuild
RUN touch backend/app/src/main.rs backend/domain/src/lib.rs backend/infra/src/lib.rs

# Build the application
RUN cargo build --release --package app

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Copy the binary
COPY --from=builder /app/target/release/app /app/app

# Create data directory
RUN mkdir -p /app/data

# Set environment variables
ENV DATABASE_URL=sqlite:/app/data/chatbot.db
ENV SERVER_ADDR=0.0.0.0:8080
ENV RUST_LOG=app=info,infra=info

EXPOSE 8080

CMD ["/app/app"]
