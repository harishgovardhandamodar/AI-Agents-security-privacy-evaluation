# ---- builder ----
FROM rust:1-bookworm AS builder
WORKDIR /app
# Cache dependency compilation.
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
# Needed at compile time: agent-eval-core embeds
# examples/scenario-packs/playbook-library.json via include_str!.
COPY examples ./examples
RUN cargo build --release -p agent-eval-dashboard

# ---- runtime ----
FROM debian:bookworm-slim
RUN apt-get update \
  && apt-get install -y --no-install-recommends ca-certificates curl \
  && rm -rf /var/lib/apt/lists/*
# Non-root, read-only-rootfs posture (mirrors the sibling AI-Agents-Patterns image).
RUN useradd -r -u 10001 -m -d /home/agent agent
USER 10001:10001
COPY --from=builder /app/target/release/agent-eval-dashboard /usr/local/bin/agent-eval-dashboard
ENV HOST=0.0.0.0 \
    PORT=8080 \
    AGENT_STORE=/data/agents.json
VOLUME ["/data"]
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --retries=3 --start-period=10s \
  CMD curl -f http://127.0.0.1:${PORT:-8080}/api/health || exit 1
ENTRYPOINT ["agent-eval-dashboard"]
