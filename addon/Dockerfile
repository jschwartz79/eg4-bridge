ARG BUILD_FROM=ghcr.io/home-assistant/amd64-base-debian:bookworm
ARG EG4_BRIDGE_REPO=https://github.com/jschwartz79/eg4-bridge.git
ARG EG4_BRIDGE_REF=main

FROM rust:1-bookworm AS builder

ARG EG4_BRIDGE_REPO
ARG EG4_BRIDGE_REF

RUN apt-get update && apt-get install -y --no-install-recommends \
    git \
    pkg-config \
    libssl-dev \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /usr/src/eg4-bridge
RUN git clone --depth 1 "${EG4_BRIDGE_REPO}" . \
    && if [ "${EG4_BRIDGE_REF}" != "main" ]; then \
        git fetch --depth 1 origin "${EG4_BRIDGE_REF}" && git checkout FETCH_HEAD; \
    fi \
    && cargo build --release

FROM ${BUILD_FROM}

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    python3 \
    python3-yaml \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /etc/eg4-bridge
COPY --from=builder /usr/src/eg4-bridge/target/release/eg4-bridge /usr/local/bin/eg4-bridge
COPY --from=builder /usr/src/eg4-bridge/doc/eg4_registers.json /etc/eg4-bridge/doc/eg4_registers.json

COPY run.sh /run.sh
RUN chmod a+x /run.sh

CMD [ "/run.sh" ]
