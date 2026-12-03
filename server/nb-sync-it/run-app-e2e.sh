#!/bin/sh
# Bout en bout nb-app ↔ serveur : deux AppCore synchronisés éditent la même note.
# Prérequis : PostgreSQL de test sur 127.0.0.1:55432 (voir ../README.md).
set -eu
cd "$(dirname "$0")"
pg_isready -h 127.0.0.1 -p 55432 >/dev/null || {
    echo "PostgreSQL absent : LC_ALL=C pg_ctl -D ../.pgdata -l ../.pgdata/server.log start" >&2
    exit 1
}
(cd .. && cargo build --bin dowze-note-server)
cargo test --test app_e2e -- --nocapture "$@"
