FROM rust:1.92-slim-bookworm as chef
RUN apt-get update && apt-get install -y pkg-config libssl-dev curl
RUN cargo install cargo-chef 
WORKDIR /app

FROM chef as planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef as cacher
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

FROM chef as builder
COPY . .
COPY --from=cacher /app/target target
COPY --from=cacher /usr/local/cargo /usr/local/cargo

ARG SERVICE_NAME
RUN cargo build --release --bin $SERVICE_NAME

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates libssl-dev curl && rm -rf /var/lib/apt/lists/*

WORKDIR /app

ARG SERVICE_NAME
COPY --from=builder /app/target/release/$SERVICE_NAME /app/app_binary

ENV IS_DOCKER=true

CMD ["/app/app_binary"]