# syntax=docker/dockerfile:1
#
# Built once per platform (buildx + QEMU) instead of cross-compiling, so the
# aarch64 link step uses the correct linker. The image ends up FROM scratch
# with a single static musl binary.
FROM rust:1-alpine AS build

RUN apk add --no-cache musl-dev

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release --locked \
 && cp target/release/oci-idle-keeper /out

FROM scratch
COPY --from=build /out /keeper
ENTRYPOINT ["/keeper"]
