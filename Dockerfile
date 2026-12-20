# Multi-stage build for minimal production image

# Web console: built from web/ so the released image serves the UI (ZORVIA_WEB_DIR below).
FROM node:26-bookworm-slim@sha256:5df79989ed685e09f0a98019db4cebfb22fb9df1a53c0161664a011f7ff6b0f1 AS web
WORKDIR /web
COPY web/package.json web/package-lock.json ./
RUN npm ci --legacy-peer-deps
COPY web/ ./
RUN npm run build

# Cargo.lock is lockfile format v4 (has been since 0.3.0), which needs
# Cargo 1.78+ to even parse -- `cargo build --locked` fails immediately
# on anything older, independent of the crate's own rust-version MSRV.
FROM rust:1.100-slim-bookworm@sha256:7c7d4eb4d05b7781187a327809466cfddf29753f6defdc3d19a0e291951b7a37 AS builder

# openssl-sys needs pkg-config + the OpenSSL dev headers to find the system
# OpenSSL, and rusqlite's "bundled" feature compiles SQLite's C amalgamation
# from source -- the slim base image has none of gcc/pkg-config/libssl-dev
# (GitHub's hosted runners do, which is why the plain `cargo build` CI job
# never hit this).
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /build

# Cache dependency compilation
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && echo "" > src/lib.rs \
    && cargo build --release --locked 2>/dev/null || true \
    && rm -rf src

# Build actual source. `zorvia cloud` embeds the Terraform modules with include_str!, so they must be here too.
COPY src/ src/
COPY terraform/cloud/ terraform/cloud/
# The dummy sources above were compiled moments ago; COPY keeps the checkout's
# older mtimes, so without this cargo reuses the stub and ships a no-op binary.
RUN touch src/main.rs src/lib.rs && cargo build --release --locked && strip target/release/zorvia

# Runtime image
FROM debian:bookworm-slim@sha256:734a72b3d6142a71993b4bc580ca01d8ca687f77a2c422d96a961d3376b179bc

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates openssh-client \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /build/target/release/zorvia /usr/local/bin/zorvia
COPY --from=web /web/dist /usr/share/zorvia/web
ENV ZORVIA_WEB_DIR=/usr/share/zorvia/web

RUN useradd -u 10001 -m zorvia
USER zorvia

# Health checking is handled by Kubernetes probes (livenessProbe/readinessProbe)
# targeting /api/v1/health on the running server.

ENTRYPOINT ["zorvia"]
CMD ["api", "api-serve"]
