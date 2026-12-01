FROM rust:1-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /usr/src/eg4-bridge
COPY Cargo.toml Cargo.lock build.rs ./
COPY src src
COPY db db
RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /etc/eg4-bridge
COPY --from=builder /usr/src/eg4-bridge/target/release/eg4-bridge /usr/local/bin/eg4-bridge
COPY doc/eg4_registers.json /etc/eg4-bridge/doc/eg4_registers.json

ENTRYPOINT ["/usr/local/bin/eg4-bridge", "-c", "/etc/config.yaml"]
