# Этап сборки
FROM rust:1.92-slim-bookworm as builder

RUN apt-get update && apt-get install -y pkg-config libssl-dev

WORKDIR /app

COPY . .

ARG SERVICE_NAME

RUN cargo build --release --bin $SERVICE_NAME

# Этап выполнения
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates libssl-dev && rm -rf /var/lib/apt/lists/*

WORKDIR /app

ARG SERVICE_NAME

COPY --from=builder /app/target/release/$SERVICE_NAME /app/app_binary

ENV IS_DOCKER=true

CMD ["/app/app_binary"]