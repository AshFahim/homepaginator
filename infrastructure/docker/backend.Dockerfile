# Rust API image. The same binary serves the API (`serve`, default) and applies migrations
# (`migrate`, run as a separate one-shot deploy step with the owner role).
FROM rust:1.85-bookworm AS build
WORKDIR /src
# Dependency layer (cached until Cargo.toml/Cargo.lock change).
COPY backend/Cargo.toml backend/Cargo.lock backend/rust-toolchain.toml ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && touch src/lib.rs \
    && cargo build --release --locked && rm -rf src
COPY backend/ ./
# Compile-time query checks use the committed .sqlx data; no database during the build.
ENV SQLX_OFFLINE=true
RUN touch src/main.rs src/lib.rs && cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 10001 --no-create-home --shell /usr/sbin/nologin app \
    && mkdir -p /data/assets && chown app /data/assets
COPY --from=build /src/target/release/homepaginator-api /usr/local/bin/homepaginator-api
USER 10001
ENV BIND_ADDRESS=0.0.0.0:8080 \
    LOG_FORMAT=json \
    RUST_LOG=info
EXPOSE 8080
HEALTHCHECK --interval=15s --timeout=5s --start-period=10s CMD ["homepaginator-api", "healthcheck"]
ENTRYPOINT []
CMD ["homepaginator-api", "serve"]
