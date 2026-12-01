# syntax=docker/dockerfile:1
FROM rust:1.100.1-trixie AS builder
WORKDIR /usr/src/discord-aoc
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo install --locked --path .

FROM debian:13-slim AS runtime
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/local/cargo/bin/discord-aoc /usr/local/bin/discord-aoc
CMD ["discord-aoc"]
