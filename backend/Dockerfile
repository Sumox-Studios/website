# syntax=docker/dockerfile:1

# ---- Build ---------------------------------------------------------------
FROM rust:1-bookworm AS builder
WORKDIR /app

# Cache dependencies separately from the application source.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && echo "" > src/lib.rs \
    && cargo build --release --locked \
    && rm -rf src target/release/deps/sumox_api* target/release/sumox-api*

COPY src ./src
COPY migrations ./migrations
COPY openapi ./openapi
ARG GIT_SHA=""
ENV GIT_SHA=${GIT_SHA}
RUN touch src/main.rs src/lib.rs && cargo build --release --locked

# ---- Runtime -------------------------------------------------------------
# Distroless: no shell or package manager. TLS roots are bundled in the binary
# (rustls + webpki-roots), so no system CA store is needed.
FROM gcr.io/distroless/cc-debian12:nonroot AS runtime

COPY --from=builder /app/target/release/sumox-api /usr/local/bin/sumox-api

USER nonroot
ENV API_HOST=0.0.0.0 \
    API_PORT=8080 \
    LOG_FORMAT=json \
    TRUST_PROXY=true
EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
    CMD ["/usr/local/bin/sumox-api", "healthcheck"]

ENTRYPOINT ["/usr/local/bin/sumox-api"]
