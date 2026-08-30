FROM rust:1-slim AS builder
WORKDIR /src
COPY compiler ./compiler
RUN cargo build --manifest-path compiler/Cargo.toml --release --locked

FROM debian:bookworm-slim
COPY --from=builder /src/compiler/target/release/ketline /usr/local/bin/ketline
ENTRYPOINT ["ketline"]
CMD ["version", "--json"]
