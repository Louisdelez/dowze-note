-- Phase 5 : synchronisation des calendriers (Google Calendar, Microsoft Graph, flux ICS),
-- jetons d'accès mis en cache, jetons de synchronisation incrémentale, canaux de notification,
-- journal des événements bruts pour les clients, extractions de syllabus.

alter table calendar_connections
    add column if not exists managed              boolean not null default false,
    add column if not exists access_token_enc     bytea,
    add column if not exists access_expires_at_ms bigint,
    -- Google : nextSyncToken ; Microsoft : @odata.deltaLink.
    add column if not exists sync_token           text,
    add column if not exists sync_window_start_ms bigint,
    add column if not exists sync_window_end_ms   bigint,
    add column if not exists last_sync_at_ms      bigint,
    add column if not exists last_error           text,
    -- Google : identifiant de canal ; Microsoft : identifiant d'abonnement.
    add column if not exists push_channel_id      text,
    -- Google : resourceId.
    add column if not exists push_resource_id     text,
    -- Google : jeton du canal ; Microsoft : clientState (vérifiés à chaque notification).
    add column if not exists push_token           text,
    add column if not exists push_expires_at_ms   bigint,
    -- Notification reçue, synchronisation à faire.
    add column if not exists dirty                boolean not null default false;

create index if not exists calendar_connections_push on calendar_connections (push_channel_id);

-- Flux ICS interrogés par le serveur (URL chiffrée, api-serveur §16).
create table if not exists calendar_ics_subscriptions (
    subscription_id     uuid primary key,
    user_id             uuid not null references users(user_id) on delete cascade,
    url_enc             bytea not null,
    host                text not null,
    name                text,
    etag                text,
    last_modified       text,
    content_hash        text,
    health              text not null default 'healthy',
    event_count         integer not null default 0,
    last_fetched_at_ms  bigint,
    next_fetch_at_ms    bigint not null default 0,
    created_at_ms       bigint not null
);

create index if not exists calendar_ics_due on calendar_ics_subscriptions (next_fetch_at_ms);

-- Éléments bruts par source (séries, exceptions, événements ponctuels), format
-- `nb_calendar::providers::ProviderItem` ; `seq` : journal des changements par utilisateur.
create table if not exists calendar_items (
    user_id         uuid not null references users(user_id) on delete cascade,
    source_id       uuid not null,
    provider        text not null,
    item_id         text not null,
    -- Série d'une exception (sinon l'élément lui-même).
    root_id         text not null,
    data            jsonb not null,
    deleted         boolean not null default false,
    seq             bigint not null,
    updated_at_ms   bigint not null,
    primary key (user_id, source_id, item_id)
);

create index if not exists calendar_items_seq on calendar_items (user_id, seq);
create index if not exists calendar_items_root on calendar_items (user_id, source_id, root_id);

create table if not exists calendar_seq (
    user_id         uuid primary key references users(user_id) on delete cascade,
    seq             bigint not null default 0,
    -- Séquences antérieures à `floor` purgées : un client plus ancien relit tout.
    floor           bigint not null default 0
);

-- Extractions de syllabus (reprise d'une tentative sans repayer le modèle).
create table if not exists syllabus_extractions (
    extraction_id   uuid primary key,
    user_id         uuid not null references users(user_id) on delete cascade,
    input_hash      text not null,
    result          jsonb not null,
    created_at_ms   bigint not null
);

create index if not exists syllabus_extractions_hash on syllabus_extractions (user_id, input_hash);
