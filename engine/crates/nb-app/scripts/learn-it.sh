#!/bin/sh
# Client Learn / IA de nb-app contre le vrai serveur Dowze Note (fournisseur de démonstration, sans clé
# Anthropic). Prérequis : PostgreSQL de test sur 127.0.0.1:55432 (voir server/README.md).
#
#   engine/crates/nb-app/scripts/learn-it.sh
#
# Le script crée une base jetable, lance `dowze-note-server` (offre `unlimited`) sur un port libre,
# crée un compte et une note, puis lance le test ignoré `real_server_learn_and_chat`.
set -eu
ROOT=$(cd "$(dirname "$0")/../../../.." && pwd)
pg_isready -h 127.0.0.1 -p 55432 >/dev/null || {
    echo "PostgreSQL absent : (cd $ROOT/server && LC_ALL=C pg_ctl -D .pgdata -l .pgdata/server.log start)" >&2
    exit 1
}
DB="dowze_note_learn_it_$$"
createdb -h 127.0.0.1 -p 55432 -U dowze_note "$DB"
PORT=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
DIR=$(mktemp -d)
(cd "$ROOT/server" && cargo build --bin dowze-note-server)
DATABASE_URL="postgres://dowze_note@127.0.0.1:55432/$DB" DOWZE_NOTE_BIND="127.0.0.1:$PORT" DOWZE_NOTE_PUBLIC_URL="http://127.0.0.1:$PORT" \
    DOWZE_NOTE_STORAGE_DIR="$DIR/blobs" DOWZE_NOTE_DEFAULT_PLAN=unlimited DOWZE_NOTE_SIGNING_SECRET=learn-it DOWZE_NOTE_RATE_LIMIT_PER_MINUTE=100000 \
    RUST_LOG=warn "$ROOT/server/target/debug/dowze-note-server" >"$DIR/server.log" 2>&1 &
PID=$!
cleanup() {
    kill "$PID" 2>/dev/null || true
    wait "$PID" 2>/dev/null || true
    dropdb -h 127.0.0.1 -p 55432 -U dowze_note "$DB" 2>/dev/null || true
    rm -rf "$DIR"
}
trap cleanup EXIT
BASE="http://127.0.0.1:$PORT"
i=0
until curl -fs "$BASE/healthz" >/dev/null; do
    i=$((i + 1))
    [ "$i" -lt 300 ] || { cat "$DIR/server.log"; exit 1; }
    sleep 0.1
done
H="Dowze-Note-Client: it/1.0.0 (1)"
TOKEN=$(curl -fs -H "$H" -H 'Content-Type: application/json' -d '{"email":"learn-it@example.test","password":"mot-de-passe-de-test","display_name":"Learn"}' "$BASE/v1/auth/register" |
    python3 -c 'import json,sys; print(json.load(sys.stdin)["tokens"]["access_token"])')
WS=$(curl -fs -H "$H" -H "Authorization: Bearer $TOKEN" "$BASE/v1/library" |
    python3 -c 'import json,sys; print([w for w in json.load(sys.stdin)["workspaces"] if w["kind"] == "private"][0]["workspace_id"])')
NOTE=$(python3 -c 'import uuid; print(uuid.uuid4())')
MUT=$(python3 -c 'import uuid; print(uuid.uuid4())')
curl -fs -H "$H" -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
    -d "{\"mutations\":[{\"mutation_id\":\"$MUT\",\"issued_at_ms\":0,\"type\":\"note.create\",\"args\":{\"note_id\":\"$NOTE\",\"workspace_id\":\"$WS\",\"title\":\"Biologie cellulaire\"}}]}" \
    "$BASE/v1/library/mutations" >/dev/null
cd "$ROOT/engine"
DOWZE_NOTE_LEARN_IT_URL="$BASE" DOWZE_NOTE_LEARN_IT_TOKEN="$TOKEN" DOWZE_NOTE_LEARN_IT_NOTE="$NOTE" \
    CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/engine/target-app}" \
    cargo test -p nb-app --lib real_server_learn_and_chat -- --ignored --nocapture
