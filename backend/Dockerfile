# ─────────────────────────────────────────────
# Stage 1 — Build  (linux/amd64)
# ─────────────────────────────────────────────
FROM --platform=linux/amd64 rust:1.86-slim AS builder

# System deps needed to compile reqwest (OpenSSL) and other crates
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Cache dependencies before copying source
# (copy manifests first so Docker layer-caches the dep compile step)
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src && echo 'fn main(){}' > src/main.rs
RUN cargo build --release 2>/dev/null || true
RUN rm -f src/main.rs

# Copy real source and build
COPY src ./src
RUN touch src/main.rs
RUN cargo build --release

# ─────────────────────────────────────────────
# Stage 2 — Runtime  (linux/amd64)
# ─────────────────────────────────────────────
FROM --platform=linux/amd64 debian:bookworm-slim AS runtime

# Runtime deps: ca-certs (HTTPS), ffmpeg (video merge), libssl
RUN apt-get update && apt-get install -y \
    ca-certificates \
    ffmpeg \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy compiled binary
COPY --from=builder /app/target/release/backend ./backend

# Copy static assets served by the API
COPY viewer.html ./viewer.html

# Output dir — jobs write here; mount a volume in production
RUN mkdir -p output

# Port the axum server listens on
EXPOSE 3000

# Default: run as API server
# Override with: docker run ... ./backend (CLI mode)
CMD ["./backend", "serve"]
