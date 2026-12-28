# Compilación
FROM rust:1-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release && rm -rf src

COPY src ./src
COPY static ./static
COPY templates ./templates
RUN touch src/main.rs && cargo build --release

# Imagen final ligera
FROM debian:bookworm-slim

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/amaterasu /app/amaterasu
COPY static ./static
COPY templates ./templates

EXPOSE 3000

CMD ["./amaterasu"]