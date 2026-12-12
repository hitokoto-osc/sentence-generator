FROM rust:1.100.0-alpine AS builder
RUN apk add --no-cache build-base git perl
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY data/config.example.toml ./data/config.example.toml
ARG BUILD_TAG=unknown
ARG BUILD_COMMIT_TIME=unknown
ARG BUILD_VERSION=2.1.0
ENV GENERATOR_BUILD_TAG=$BUILD_TAG GENERATOR_COMMIT_TIME=$BUILD_COMMIT_TIME GENERATOR_BUILD_VERSION=$BUILD_VERSION
RUN cargo build --locked --release -p hitokoto-sentence-generator --bin generator

FROM alpine:3.23
RUN apk add --no-cache git openssh-client ca-certificates tzdata
ENV TZ=Asia/Shanghai
WORKDIR /app
COPY --from=builder /src/target/release/generator ./generator
COPY data/openssl-legacy.cnf /app/openssl-legacy.cnf
COPY data/config.example.toml ./data/config.example.toml
VOLUME ["/app/data"]
ENTRYPOINT ["./generator", "start"]
