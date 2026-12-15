FROM rust:1-trixie AS builder
WORKDIR /app

# Copy only what the build needs. Leave out .cargo/config.toml, which is
# specific to the Windows development machine, and .env.
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY templates ./templates
RUN cargo build --release --locked

# Build one database per deck, so that the server starts immediately.
COPY static ./static
RUN set -eu; \
    for d in static/*/; do \
      id=$(basename "$d"); \
      [ -d "static/$id/md" ] || [ -d "static/$id/img" ] || continue; \
      PORT=3000 DECK_ID="$id" ./target/release/rust-flashcards & pid=$!; \
      curl -sf --retry 120 --retry-delay 1 --retry-connrefused -o /dev/null http://127.0.0.1:3000/; \
      kill "$pid"; wait "$pid" || true; \
    done

FROM debian:trixie-slim
WORKDIR /app
COPY --from=builder /app/target/release/rust-flashcards ./
COPY --from=builder /app/*.db ./
COPY --from=builder /app/static ./static
CMD ["./rust-flashcards"]
