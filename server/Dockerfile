# Image du serveur Dowze Note : construction multi-étapes, exécution « distroless ».
# Contexte = racine du dépôt (le serveur dépend de engine/crates/nb-model et nb-proto) :
#   docker build -f server/Dockerfile -t dowze-note-server .
FROM rust:1-bookworm AS build
# Parallélisme borné (le serveur de construction héberge aussi la production).
ARG CARGO_BUILD_JOBS=6
ENV CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS}
WORKDIR /src
COPY engine/Cargo.toml engine/Cargo.lock engine/
COPY engine/crates engine/crates
COPY server server
WORKDIR /src/server
RUN cargo build --release --locked --bin dowze-note-server \
    && cp target/release/dowze-note-server /dowze-note-server

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /dowze-note-server /usr/local/bin/dowze-note-server
ENV DOWZE_NOTE_BIND=0.0.0.0:8080 \
    DOWZE_NOTE_ADMIN_BIND=0.0.0.0:9090 \
    DOWZE_NOTE_LOG_JSON=1
EXPOSE 8080 9090
USER nonroot
ENTRYPOINT ["/usr/local/bin/dowze-note-server"]
