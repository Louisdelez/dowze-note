//! Compaction (§5.6) et matérialisation côté serveur avec `nb-model`.
//!
//! Un instantané est l'encodage `Note::snapshot_bytes` de l'état après l'op `up_to_seq`. Il est
//! produit quand la queue dépasse le seuil d'ops ou d'octets, stocké dans le stockage objet, et
//! sert de base à `GET /snapshot`, à l'historique et à la suppression des ops au-delà de la
//! rétention.

use bytes::Bytes;
use futures::TryStreamExt;
use nb_model::ids::SiteId;
use nb_model::note::{Note, NoteHeader};
use nb_model::op::Op;
use nb_proto::{DeliveredOp, WireOp};
use sqlx::Row;
use uuid::Uuid;

use crate::util::to_nb;
use crate::AppState;

/// Ligne de journal relue en base.
pub fn row_to_delivered(r: &sqlx::postgres::PgRow) -> DeliveredOp {
    let replica: i32 = r.get("replica_id");
    let counter: i64 = r.get("counter");
    let seq: i64 = r.get("seq");
    DeliveredOp {
        server_seq: r.get::<i64, _>("server_seq") as u64,
        server_time_ms: r.get("server_time_ms"),
        op: WireOp {
            id: nb_model::ids::OpId::new(SiteId(replica as u16), counter as u32),
            seq: seq as u32,
            bytes: r.get("body"),
        },
    }
}

/// Lit les ops `(after, upto]` par tranches.
pub async fn read_ops(app: &AppState, note: Uuid, after: u64, upto: u64, limit: i64) -> sqlx::Result<Vec<DeliveredOp>> {
    let rows = sqlx::query(
        "select server_seq, server_time_ms, replica_id, counter, seq, body from note_ops
         where note_id = $1 and server_seq > $2 and server_seq <= $3 order by server_seq limit $4",
    )
    .bind(note)
    .bind(after as i64)
    .bind(upto as i64)
    .bind(limit)
    .fetch_all(&app.db)
    .await?;
    Ok(rows.iter().map(row_to_delivered).collect())
}

/// Dernier instantané au plus à `upto` : `(up_to_seq, octets)`.
pub async fn latest_snapshot(app: &AppState, note: Uuid, upto: u64) -> anyhow::Result<Option<(u64, Bytes)>> {
    let row: Option<(i64, String)> = sqlx::query_as(
        "select up_to_seq, object_key from note_snapshots where note_id = $1 and up_to_seq <= $2 order by up_to_seq desc limit 1",
    )
    .bind(note)
    .bind(upto as i64)
    .fetch_optional(&app.db)
    .await?;
    match row {
        None => Ok(None),
        Some((seq, key)) => Ok(Some((seq as u64, app.store.get(&key).await?))),
    }
}

/// Note matérialisée par le serveur jusqu'à `upto`, avec la table `OpId → server_seq` des ops
/// rejouées. `from_base` : partir du plus ancien instantané nécessaire (historique) plutôt que
/// du plus récent.
pub async fn materialize(app: &AppState, note: Uuid, upto: u64, oldest_base: bool) -> anyhow::Result<(Note, Vec<(nb_model::ids::OpId, u64)>, u64)> {
    let header: (i64, Uuid) = sqlx::query_as("select created_at_ms, owner_id from notes where note_id = $1").bind(note).fetch_one(&app.db).await?;
    let first_op: Option<i64> = sqlx::query_scalar("select min(server_seq) from note_ops where note_id = $1").bind(note).fetch_one(&app.db).await?;
    // Base nécessaire : instantané couvrant les ops supprimées, sinon le plus récent (accélère).
    let base = if oldest_base {
        match first_op {
            Some(f) if f > 1 => latest_snapshot(app, note, (f - 1) as u64).await?,
            _ => None,
        }
    } else {
        latest_snapshot(app, note, upto).await?
    };
    let (mut model, mut after) = match base {
        Some((seq, bytes)) => (Note::from_snapshot(SiteId::SERVER, &bytes, std::iter::empty())?, seq),
        None => {
            let h = NoteHeader { note_id: to_nb(note), created_at: header.0, creator: Some(header.1.to_string()), legacy_note_id: None, schema: 1 };
            (Note::new(h, SiteId::SERVER), 0)
        }
    };
    let mut map = Vec::new();
    loop {
        let chunk = read_ops(app, note, after, upto, 5_000).await?;
        if chunk.is_empty() {
            break;
        }
        for d in &chunk {
            let op: Op = d.to_op()?;
            map.push((op.id, d.server_seq));
            model.receive(op);
        }
        after = chunk.last().map(|d| d.server_seq).unwrap_or(after);
        if after >= upto {
            break;
        }
    }
    Ok((model, map, after))
}

/// Produit et enregistre un instantané à `upto`.
pub async fn snapshot_note(app: &AppState, note: Uuid, upto: u64) -> anyhow::Result<()> {
    let t0 = std::time::Instant::now();
    let (model, _, reached) = materialize(app, note, upto, false).await?;
    let bytes = model.snapshot_bytes();
    let key = format!("snapshots/{note}/{reached:012}");
    let size = bytes.len() as i64;
    app.store.put(&key, Bytes::from(bytes)).await?;
    sqlx::query("insert into note_snapshots (note_id, up_to_seq, object_key, size_bytes, created_at_ms) values ($1,$2,$3,$4,$5) on conflict do nothing")
        .bind(note)
        .bind(reached as i64)
        .bind(&key)
        .bind(size)
        .bind(app.clock.now_ms())
        .execute(&app.db)
        .await?;
    metrics::counter!("dowze_note_snapshots_total").increment(1);
    tracing::info!(note = %note, up_to_seq = reached, size, ms = t0.elapsed().as_millis() as u64, "instantané produit");
    Ok(())
}

/// Supprime les ops antérieures à la rétention et couvertes par un instantané conservé.
pub async fn prune_ops(app: &AppState) -> anyhow::Result<u64> {
    let cutoff = app.clock.now_ms() - app.cfg.history_retention_days * 86_400_000;
    let notes: Vec<(Uuid, i64)> = sqlx::query_as(
        "select s.note_id, max(s.up_to_seq) from note_snapshots s join notes n on n.note_id = s.note_id
         where s.created_at_ms < $1 group by s.note_id",
    )
    .bind(cutoff)
    .fetch_all(&app.db)
    .await?;
    let mut total = 0;
    for (note, seq) in notes {
        let r = sqlx::query("delete from note_ops where note_id = $1 and server_seq <= $2 and server_time_ms < $3")
            .bind(note)
            .bind(seq)
            .bind(cutoff)
            .execute(&app.db)
            .await?;
        total += r.rows_affected();
    }
    Ok(total)
}

/// Lit tout le journal d'une note sous forme de flux (export).
pub async fn all_ops(app: &AppState, note: Uuid) -> anyhow::Result<Vec<DeliveredOp>> {
    let rows: Vec<sqlx::postgres::PgRow> = sqlx::query(
        "select server_seq, server_time_ms, replica_id, counter, seq, body from note_ops where note_id = $1 order by server_seq",
    )
    .bind(note)
    .fetch(&app.db)
    .try_collect()
    .await?;
    Ok(rows.iter().map(row_to_delivered).collect())
}
