# syntax=docker/dockerfile:1
# The docs site (examples/site) as a static web app: built to wasm, served over plain HTTP on port 80 by
# static-web-server (compressed, every file revalidated). HTTPS comes from the proxy in front (Traefik).
#
#   docker build -t shadcn-ui-rs-site .
#   docker run --rm -p 8080:80 shadcn-ui-rs-site                     # http://localhost:8080
#
# WebGPU needs HTTPS (or localhost); over plain HTTP from another machine the page paints on the CPU.

FROM rust:1.99.1-bookworm AS build
# Rune's web build script reads cargo metadata and Cargo.lock with python3.
RUN apt-get update && apt-get install -y --no-install-recommends python3 && rm -rf /var/lib/apt/lists/*
# wasm-bindgen-cli must be the version Cargo.lock has (scripts/web-build.sh stops and says so if it differs).
RUN rustup target add wasm32-unknown-unknown && cargo install wasm-bindgen-cli --version 0.2.129 --locked
WORKDIR /src
COPY . .
# The caches keep crates.io, the Rune checkout and the build between image builds. The output lands in preview/site.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/src/target \
    PACKAGE=site scripts/web-build.sh

FROM joseluisq/static-web-server:2.44
COPY --from=build /src/preview/site /public
COPY <<'EOF' /sws.toml
[general]
root = "/public"
port = 80
# Its own headers give .js and .wasm a long max-age; these files keep their names from build to build.
cache-control-headers = false

[advanced]
[[advanced.headers]]
source = "**"
# Revalidate every file, so a new image is seen at once.
headers = { Cache-Control = "no-cache" }
EOF
ENV SERVER_CONFIG_FILE=/sws.toml
