# syntax=docker/dockerfile:1
# The docs site (examples/site) as a static web app: built to wasm, served by Caddy.
#
#   docker build -t shadcn-ui-rs-site .
#   docker run --rm -p 8080:80 shadcn-ui-rs-site                     # http://localhost:8080
#   docker run -d -p 80:80 -p 443:443 -v caddy-data:/data \
#     -e SITE_ADDRESS=docs.example.com shadcn-ui-rs-site              # HTTPS, certificate from Let's Encrypt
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

FROM caddy:2.11.9-alpine
COPY <<'EOF' /etc/caddy/Caddyfile
{$SITE_ADDRESS::80} {
	root * /srv
	encode zstd gzip
	# app.js and app_bg.wasm keep their names from build to build: revalidate them, so a new image is seen at once.
	header Cache-Control "no-cache"
	file_server
}
EOF
COPY --from=build /src/preview/site /srv
