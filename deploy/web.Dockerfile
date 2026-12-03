# Image « web » de notes.dowze.ch : site vitrine (/), app web + PWA (/app/), mandataire de l'API (/v1/).
# Contexte = racine du dépôt :  docker build -f deploy/web.Dockerfile -t dowze-note-web .
FROM rust:1-bookworm AS build
ARG CARGO_BUILD_JOBS=6
ENV CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS}
RUN rustup target add wasm32-unknown-unknown \
 && cargo install wasm-bindgen-cli --version 0.2.130 --locked
# Pas de wasm-opt : le binaryen de Debian bookworm est trop ancien pour le wasm du Rust actuel
# (table externref corrompue au démarrage). Les fichiers sont compressés par nginx (gzip).
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY apps/dowze-note apps/dowze-note
COPY engine engine
COPY apps/dowze-note-web apps/dowze-note-web
RUN cd apps/dowze-note-web && OUT=/dist ./build.sh

FROM nginx:1.29-alpine
COPY deploy/nginx.conf /etc/nginx/nginx.conf
COPY site/ /srv/www/
COPY --from=build /dist/ /srv/www/app/
USER nginx
EXPOSE 8080
