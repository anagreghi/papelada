FROM rust:1.97-slim-bookworm AS construcao
WORKDIR /app
# Compila as dependências antes, para reaproveitar esta camada quando só o código muda.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && touch src/lib.rs \
    && cargo build --release --locked && rm -rf src
COPY . .
RUN touch src/main.rs src/lib.rs && cargo build --release --locked

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=construcao /app/target/release/papelada /usr/local/bin/
EXPOSE 3000
CMD ["papelada"]
