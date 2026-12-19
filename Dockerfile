FROM rust:1.88-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock* ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/kelvin-inbox /usr/local/bin/kelvin-inbox
COPY data ./data
ENV SERVE=1
EXPOSE 8080
CMD ["kelvin-inbox"]
