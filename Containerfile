# syntax=docker/dockerfile:1
FROM --platform=$BUILDPLATFORM rust:1-alpine AS build

ARG TARGETPLATFORM
RUN apk add --no-cache musl-dev

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN case "$TARGETPLATFORM" in \
      linux/amd64) RUST_TARGET=x86_64-unknown-linux-musl ;; \
      linux/arm64) RUST_TARGET=aarch64-unknown-linux-musl ;; \
      *) echo "unsupported platform: $TARGETPLATFORM" >&2; exit 1 ;; \
    esac \
 && rustup target add "$RUST_TARGET" \
 && cargo build --release --locked --target "$RUST_TARGET" \
 && cp "target/$RUST_TARGET/release/oci-idle-keeper" /out

FROM scratch
COPY --from=build /out /keeper
ENTRYPOINT ["/keeper"]
