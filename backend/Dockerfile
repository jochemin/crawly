# Build stage
FROM rust:1.75-slim-bookworm AS builder

WORKDIR /app

# Accept SQLX_OFFLINE build arg
ARG SQLX_OFFLINE=false
ENV SQLX_OFFLINE=${SQLX_OFFLINE}

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user for build (good practice)
RUN useradd -m -u 1000 -s /bin/bash appuser

# Copy manifests first (better layer caching)
COPY Cargo.toml Cargo.lock ./

# Copy SQLx offline data (needed for offline builds) - puede no existir
RUN mkdir -p .sqlx
COPY .sqlx/* ./.sqlx/ 2>/dev/null || echo "No offline data found, will compile without it"

# Copy source
COPY src ./src
COPY migrations ./migrations

# List contents for debugging
RUN ls -la && ls -la .sqlx/ 2>/dev/null || echo "No .sqlx directory"

# Build release binary
RUN cargo build --release

# Runtime stage - distroless for minimal attack surface
# Using debian slim with non-root as distroless can be tricky with migrations
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies only
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    curl \
    && rm -rf /var/lib/apt/lists/* \
    && apt-get clean

# Create non-root user
RUN groupadd -r appgroup -g 1000 && \
    useradd -r -u 1000 -g appgroup -s /sbin/nologin -d /app appuser

# Copy binary from builder
COPY --from=builder --chown=appuser:appgroup /app/target/release/bnetwork /usr/local/bin/bnetwork

# Copy migrations with correct ownership
COPY --from=builder --chown=appuser:appgroup /app/migrations ./migrations

# Switch to non-root user
USER appuser

# Expose API port
EXPOSE 3000

# Health check - calls the /health endpoint
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -f http://localhost:3000/health || exit 1

# Run the binary
ENTRYPOINT ["bnetwork"]
