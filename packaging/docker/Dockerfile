# syntax=docker/dockerfile:1.7

# ArgusOS CLI only. The Tauri desktop application and the React frontend are
# deliberately not part of this image.
ARG RUST_VERSION=1.100.1
ARG RUST_IMAGE_DIGEST=sha256:e8e9a26557403bec5a37ba8b0c3f57ec0992f984ade7dee820071ab418a86b85
ARG RUNTIME_IMAGE_DIGEST=sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd

FROM rust:${RUST_VERSION}-bookworm@${RUST_IMAGE_DIGEST} AS build

ARG CARGO_BUILD_JOBS=2
ENV CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS}

WORKDIR /src

# Copy the workspace manifests and the Rust crates, but not the desktop app.
# The desktop member is removed only in this copied build layer, never in the
# repository. Cargo is then allowed to prune desktop-only lock entries while
# retaining the pinned versions of every CLI dependency.
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates

RUN grep -q 'apps/desktop/src-tauri' Cargo.toml \
    && sed -i '/apps\/desktop\/src-tauri/d' Cargo.toml \
    && ! grep -q 'apps/desktop/src-tauri' Cargo.toml \
    && cargo build --release -p argus-cli \
    && test -x target/release/argus \
    && test "$(head -c 4 target/release/argus | od -An -t x1 | tr -d ' \n')" = "7f454c46"

# Prepare the persistent-data directory with the distroless non-root owner.
# Docker copies this ownership and mode into a fresh named volume.
RUN mkdir -p /out/data \
    && touch /out/data/.keep \
    && chown -R 65532:65532 /out/data \
    && chmod 0700 /out/data

FROM gcr.io/distroless/cc-debian13:nonroot@${RUNTIME_IMAGE_DIGEST} AS runtime

# Distroless cc-debian13 supplies glibc, libgcc and CA roots without a shell,
# package manager, Node, Rust, Cargo or frontend tooling.
COPY --from=build --chown=65532:65532 /src/target/release/argus /usr/local/bin/argus
COPY --from=build --chown=65532:65532 /out/data /data
COPY --chown=65532:65532 LICENSE /usr/share/doc/argusos/LICENSE

# ARGUS_HOME is the only writable application state. /workspace is a neutral
# place for explicitly mounted, normally read-only host documents.
ENV ARGUS_HOME=/data \
    HOME=/data

WORKDIR /workspace
VOLUME ["/data"]
USER 65532:65532

# No server mode and no healthcheck: every invocation is a one-shot CLI call.
ENTRYPOINT ["/usr/local/bin/argus"]
CMD ["--help"]

LABEL org.opencontainers.image.title="ArgusOS CLI" \
      org.opencontainers.image.description="Headless ArgusOS CLI for local-first indexing, search, memory and agent runtime." \
      org.opencontainers.image.version="0.2.0" \
      org.opencontainers.image.licenses="Apache-2.0" \
      org.opencontainers.image.base.name="gcr.io/distroless/cc-debian13:nonroot" \
      org.opencontainers.image.base.digest="sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd"
