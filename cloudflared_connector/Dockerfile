# The binary is cross-compiled on the build machine's own platform: the Supervisor builds with BuildKit
# (docker buildx build --platform), which sets BUILDPLATFORM and TARGETARCH. Rust's musl targets bring their own C
# runtime and linker, so nothing else is installed. On a Raspberry Pi both platforms are aarch64. The glibc-hosted toolchain compiles in
# half the time of Alpine's. Tags and index digests pinned.
FROM --platform=$BUILDPLATFORM rust:1.98.1-slim-trixie@sha256:4cd829461bd5c4d511c32e269da9cb8929223b666519d8004e35fc8d1d771ab7 AS connector

SHELL ["/bin/bash", "-o", "pipefail", "-c"]

ARG TARGETARCH
RUN cpu="$([ "$TARGETARCH" = arm64 ] && echo aarch64 || echo x86_64)" && rustup target add "$cpu-unknown-linux-musl" \
 && printf '%s\n' '[build]' "target = '$cpu-unknown-linux-musl'" 'target-dir = "/target"' \
      "[target.$cpu-unknown-linux-musl]" 'linker = "rust-lld"' 'rustflags = ["-Clink-self-contained=yes"]' \
      > "$CARGO_HOME/config.toml"
WORKDIR /src
# The dependencies are a layer of their own, built behind an empty crate, so a source change compiles only the crate.
COPY connector/Cargo.toml connector/Cargo.lock ./
RUN mkdir src && touch src/lib.rs && echo 'fn main() {}' > src/main.rs \
 && cargo build --release --locked && rm -r src
COPY connector/src ./src
COPY connector/web ./web
COPY connector/fixtures ./fixtures
# The sources can be older than the empty crate; touched, they are compiled in its place.
RUN touch src/lib.rs src/main.rs \
 && cargo build --release --locked \
 && bin="$(echo /target/*-musl/release/connector)" \
 && if readelf -l "$bin" | grep INTERP; then echo "$bin is not static" >&2; exit 1; fi \
 && install -m 755 "$bin" /connector

# Home Assistant's base image is published for amd64 and arm64 under one tag; the build's
# platform picks the matching one.
FROM ghcr.io/home-assistant/base:3.24

# The checksum check below pipes into sha256sum; failures must propagate.
SHELL ["/bin/ash", "-o", "pipefail", "-c"]

ARG BUILD_ARCH=amd64
ARG CLOUDFLARED_VERSION=2026.12.2
ARG CLOUDFLARED_SHA256_AMD64=758796d8fdea3c095a6899865e50a7a80b99d12d63a6e0e881ac14dcb1da51c2
ARG CLOUDFLARED_SHA256_AARCH64=4dcab96c353485a9b7f3919c2762f2875560553469460c821a696b6f16e2d947

# Official static binary, pinned and checksum-verified so a build cannot pick
# up a different one than was tested.
RUN apk add --no-cache ca-certificates curl \
 && case "${BUILD_ARCH}" in \
      aarch64) CF_ARCH=arm64; CF_SHA="${CLOUDFLARED_SHA256_AARCH64}" ;; \
      amd64)   CF_ARCH=amd64; CF_SHA="${CLOUDFLARED_SHA256_AMD64}" ;; \
      *)       echo "unsupported BUILD_ARCH ${BUILD_ARCH}" >&2; exit 1 ;; \
    esac \
 && curl -fsSL -o /usr/local/bin/cloudflared \
      "https://github.com/cloudflare/cloudflared/releases/download/${CLOUDFLARED_VERSION}/cloudflared-linux-${CF_ARCH}" \
 && echo "${CF_SHA}  /usr/local/bin/cloudflared" | sha256sum -c - \
 && chmod +x /usr/local/bin/cloudflared \
 && /usr/local/bin/cloudflared --version

COPY --from=connector /connector /usr/local/bin/connector
RUN /usr/local/bin/connector --version

CMD ["/usr/local/bin/connector"]

ARG BUILD_VERSION
LABEL \
    io.hass.name="Cloudflared Connector" \
    io.hass.description="Connector for a Cloudflare Tunnel that is managed in the Zero Trust dashboard" \
    io.hass.arch="${BUILD_ARCH}" \
    io.hass.type="addon" \
    io.hass.version="${BUILD_VERSION}" \
    maintainer="Lewis Heidrick" \
    org.opencontainers.image.title="Cloudflared Connector" \
    org.opencontainers.image.description="Connector for a Cloudflare Tunnel that is managed in the Zero Trust dashboard" \
    org.opencontainers.image.vendor="Lewis Heidrick" \
    org.opencontainers.image.authors="Lewis Heidrick" \
    org.opencontainers.image.licenses="MIT" \
    org.opencontainers.image.url="https://github.com/heidrickla/ha-cloudflared-connector" \
    org.opencontainers.image.source="https://github.com/heidrickla/ha-cloudflared-connector" \
    org.opencontainers.image.documentation="https://github.com/heidrickla/ha-cloudflared-connector/blob/main/cloudflared_connector/DOCS.md" \
    org.opencontainers.image.version="${BUILD_VERSION}"
