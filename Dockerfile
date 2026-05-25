# =============================================
# SolFortune Program Build
# =============================================
# Base: Ubuntu 24.04 (GLIBC 2.39)
# Tools: All pre-compiled binaries
# Only the program itself is compiled
# =============================================

FROM ubuntu:24.04 AS builder

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl build-essential pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# 1. Rust toolchain (pre-compiled, ~30s)
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
ENV PATH="/root/.cargo/bin:$PATH"

# 2. Anza Solana CLI (pre-built, ~30s)
RUN sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"
ENV PATH="/root/.local/share/solana/install/active_release/bin:$PATH"

# 3. cargo-binstall (pre-compiled, ~5s)
RUN curl -fsSL https://github.com/cargo-bins/cargo-binstall/releases/latest/download/cargo-binstall-x86_64-unknown-linux-gnu.tgz \
    | tar xz -C /usr/local/bin/

# 4. Anchor CLI (pre-compiled via cargo-binstall, ~15s)
RUN cargo-binstall anchor-cli --version 0.31.0 --no-confirm

# Verify all tools
RUN solana --version && cargo-build-sbf --version && anchor --version && cargo --version

# 5. Build the program
WORKDIR /program
COPY programs/ ./programs/
COPY Cargo.toml ./
COPY Anchor.toml ./

RUN anchor build

# ── Output ────────────────────────────────────────
FROM alpine:3.20
COPY --from=builder /program/target/deploy/solfortune.so /solfortune.so
COPY --from=builder /program/target/idl/solfortune.json /solfortune.json
COPY --from=builder /program/target/types/solfortune.ts /solfortune.ts
