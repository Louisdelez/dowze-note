# Image du serveur Encre : construction multi-étapes, exécution « distroless ».
# Contexte = racine du dépôt (le serveur dépend de engine/crates/nb-model et nb-proto) :
#   docker build -f server/Dockerfile -t encre-server .
FROM rust:1-bookworm AS build
WORKDIR /src
COPY engine/Cargo.toml engine/Cargo.lock engine/
COPY engine/crates engine/crates
COPY server server
WORKDIR /src/server
RUN cargo build --release --locked --bin encre-server \
    && cp target/release/encre-server /encre-server

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /encre-server /usr/local/bin/encre-server
ENV ENCRE_BIND=0.0.0.0:8080 \
    ENCRE_ADMIN_BIND=0.0.0.0:9090 \
    ENCRE_LOG_JSON=1
EXPOSE 8080 9090
USER nonroot
ENTRYPOINT ["/usr/local/bin/encre-server"]
