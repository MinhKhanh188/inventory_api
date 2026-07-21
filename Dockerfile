FROM rust:1.86-slim-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./

RUN mkdir -p src && echo "fn main() {}" > src/main.rs
RUN cargo build --release 2>/dev/null; true

RUN rm -rf src
COPY src ./src
RUN find src -type f -exec touch {} + && cargo build --release --bin inventory_api

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/inventory_api /app/inventory_api

EXPOSE 3123

ENV PORT=3123
ENV DATABASE_URL=sqlite:///app/inventory.db?mode=rwc

CMD ["./inventory_api"]
