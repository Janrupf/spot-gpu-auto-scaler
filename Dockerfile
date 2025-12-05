FROM rust:1-trixie AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY rackspace ./rackspace
RUN cargo build --release

FROM gcr.io/distroless/cc-debian13
COPY --from=builder /app/target/release/sgas /sgas
ENTRYPOINT ["/sgas"]
