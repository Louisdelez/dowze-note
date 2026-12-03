-- Schéma initial du serveur Dowze Note (docs/specs/api-serveur.md §22).
-- Conventions : identifiants UUID (v7 côté application), horodatages en millisecondes epoch (bigint).

-- ---------------------------------------------------------------- comptes

create table users (
    user_id                 uuid primary key,
    email                   text not null unique,
    email_verified          boolean not null default false,
    password_hash           text,
    display_name            text not null default '',
    avatar_url              text,
    locale                  text not null default 'fr',
    persona                 text,
    timezone                text not null default 'UTC',
    ai_enabled              boolean not null default true,
    settings                jsonb not null default '{}'::jsonb,
    recovery_email          text,
    library_seq             bigint not null default 0,
    trial_used              boolean not null default false,
    created_at_ms           bigint not null,
    deletion_requested_at_ms bigint,
    deleted_at_ms           bigint
);

create table federated_identities (
    provider        text not null,
    subject         text not null,
    user_id         uuid not null references users(user_id) on delete cascade,
    email           text,
    health          text not null default 'healthy',
    created_at_ms   bigint not null,
    primary key (provider, subject)
);
create index on federated_identities(user_id);

create table devices (
    device_id       uuid primary key,
    user_id         uuid not null references users(user_id) on delete cascade,
    name            text not null default '',
    platform        text not null default '',
    app_version     text not null default '',
    created_at_ms   bigint not null,
    last_seen_ms    bigint not null,
    revoked_at_ms   bigint
);
create index on devices(user_id);

create table sessions (
    session_id              uuid primary key,
    user_id                 uuid not null references users(user_id) on delete cascade,
    device_id               uuid references devices(device_id) on delete set null,
    created_at_ms           bigint not null,
    last_used_ms            bigint not null,
    refresh_expires_at_ms   bigint not null,
    revoked_at_ms           bigint,
    revoked_reason          text
);
create index on sessions(user_id);
create index on sessions(device_id);

create table refresh_tokens (
    token_hash      bytea primary key,
    session_id      uuid not null references sessions(session_id) on delete cascade,
    issued_at_ms    bigint not null,
    used_at_ms      bigint
);
create index on refresh_tokens(session_id);

-- Jetons à usage unique envoyés par e-mail (lien magique, vérification, réinitialisation).
create table auth_tokens (
    token_hash      bytea primary key,
    kind            text not null,
    user_id         uuid references users(user_id) on delete cascade,
    email           text not null,
    data            jsonb not null default '{}'::jsonb,
    expires_at_ms   bigint not null,
    used_at_ms      bigint
);

-- Codes d'autorisation OAuth 2.1 + PKCE (§2.2) et états des parcours fédérés.
create table oauth_codes (
    code_hash       bytea primary key,
    user_id         uuid not null references users(user_id) on delete cascade,
    client_id       text not null,
    redirect_uri    text not null,
    code_challenge  text,
    scope           text not null default '',
    expires_at_ms   bigint not null,
    used_at_ms      bigint
);

create table oauth_states (
    state           text primary key,
    purpose         text not null,
    provider        text not null,
    nonce           text not null,
    pkce_verifier   text not null,
    client_id       text,
    redirect_uri    text,
    code_challenge  text,
    app_state       text,
    return_to       text,
    user_id         uuid,
    expires_at_ms   bigint not null
);

create table idempotency_keys (
    user_id         uuid not null,
    key             text not null,
    method          text not null,
    path            text not null,
    status          int not null,
    content_type    text,
    body            bytea not null,
    created_at_ms   bigint not null,
    primary key (user_id, key)
);
create index on idempotency_keys(created_at_ms);

-- ---------------------------------------------------------------- droits et facturation

create table plans (
    plan            text primary key,
    display_name    text not null,
    paid            boolean not null default false,
    capabilities    jsonb not null,
    limits          jsonb not null,
    counters        jsonb not null,
    prices          jsonb not null default '[]'::jsonb,
    sort            int not null default 0
);

create table subscriptions (
    user_id             uuid primary key references users(user_id) on delete cascade,
    plan                text not null references plans(plan),
    source              text not null,
    state               text not null,
    period              text,
    renews_at_ms        bigint,
    cancel_at_ms        bigint,
    trial_ends_at_ms    bigint,
    expires_at_ms       bigint,
    external_id         text,
    updated_at_ms       bigint not null
);
create index on subscriptions(external_id);

create table usage_counters (
    user_id         uuid not null references users(user_id) on delete cascade,
    counter         text not null,
    window_start_ms bigint not null,
    used            bigint not null default 0,
    primary key (user_id, counter, window_start_ms)
);

create table redeem_codes (
    code            text primary key,
    kind            text not null,
    plan            text references plans(plan),
    days            int not null default 30,
    max_redemptions int not null default 1,
    redemptions     int not null default 0,
    owner_user_id   uuid references users(user_id) on delete cascade,
    created_at_ms   bigint not null
);
create unique index on redeem_codes(owner_user_id) where kind = 'referral';

create table code_redemptions (
    code            text not null references redeem_codes(code) on delete cascade,
    user_id         uuid not null references users(user_id) on delete cascade,
    at_ms           bigint not null,
    primary key (code, user_id)
);

create table billing_events (
    event_id        text primary key,
    provider        text not null,
    payload         jsonb not null,
    received_at_ms  bigint not null
);

-- ---------------------------------------------------------------- organisations

create table orgs (
    org_id          uuid primary key,
    name            text not null,
    industry        text,
    owner_id        uuid not null references users(user_id),
    plan            text not null default 'team',
    seats_max       int not null default 50,
    controls        jsonb not null default '{}'::jsonb,
    created_at_ms   bigint not null,
    deleted_at_ms   bigint
);

create table org_members (
    org_id          uuid not null references orgs(org_id) on delete cascade,
    email           text not null,
    user_id         uuid references users(user_id) on delete cascade,
    role            text not null,
    state           text not null,
    invited_at_ms   bigint not null,
    joined_at_ms    bigint,
    left_at_ms      bigint,
    primary key (org_id, email)
);
create unique index org_members_one_org on org_members(user_id) where state in ('active', 'inactive');

create table org_domains (
    org_id          uuid not null references orgs(org_id) on delete cascade,
    domain          text not null,
    verify_token    text not null,
    verified_at_ms  bigint,
    primary key (org_id, domain)
);

create table org_join_requests (
    request_id      uuid primary key,
    org_id          uuid not null references orgs(org_id) on delete cascade,
    user_id         uuid not null references users(user_id) on delete cascade,
    state           text not null,
    created_at_ms   bigint not null
);

create table org_licenses (
    license_id      uuid primary key,
    org_id          uuid not null references orgs(org_id) on delete cascade,
    license_key     text not null unique,
    seats           int not null,
    created_at_ms   bigint not null
);

create table audit_events (
    event_id        bigserial primary key,
    org_id          uuid not null references orgs(org_id) on delete cascade,
    type            text not null,
    actor_id        uuid,
    target_type     text,
    target_id       text,
    metadata        jsonb not null default '{}'::jsonb,
    ip              text,
    device_id       uuid,
    platform        text,
    at_ms           bigint not null
);
create index on audit_events(org_id, event_id);

-- ---------------------------------------------------------------- bibliothèque

create table workspaces (
    workspace_id    uuid primary key,
    kind            text not null,           -- private | shared
    name            text not null,
    description     text,
    default_role    text not null default 'editor',
    owner_id        uuid not null references users(user_id) on delete cascade,
    org_id          uuid references orgs(org_id) on delete set null,
    created_at_ms   bigint not null,
    updated_at_ms   bigint not null,
    deleted_at_ms   bigint
);
create unique index workspaces_one_private on workspaces(owner_id) where kind = 'private';

create table workspace_members (
    workspace_id    uuid not null references workspaces(workspace_id) on delete cascade,
    user_id         uuid not null references users(user_id) on delete cascade,
    role            text not null,
    added_at_ms     bigint not null,
    primary key (workspace_id, user_id)
);
create index on workspace_members(user_id);

create table folders (
    folder_id       uuid primary key,
    workspace_id    uuid not null references workspaces(workspace_id) on delete cascade,
    parent_id       uuid references folders(folder_id) on delete set null,
    title           text not null,
    color           text,
    emoji           text,
    locked          boolean not null default false,
    sort_key        text not null default 'm',
    kind            text not null default 'folder',
    created_at_ms   bigint not null,
    updated_at_ms   bigint not null,
    trashed_at_ms   bigint,
    field_clock     jsonb not null default '{}'::jsonb
);
create index on folders(workspace_id);

create table notes (
    note_id             uuid primary key,
    workspace_id        uuid not null references workspaces(workspace_id),
    folder_id           uuid references folders(folder_id) on delete set null,
    owner_id            uuid not null references users(user_id),
    title               text not null default '',
    created_at_ms       bigint not null,
    updated_at_ms       bigint not null,
    trashed_at_ms       bigint,
    purged_at_ms        bigint,
    head_seq            bigint not null default 0,
    last_server_time_ms bigint not null default 0,
    size_bytes          bigint not null default 0,
    has_audio           boolean not null default false,
    schema              int not null default 1,
    link_scope          text not null default 'restricted',
    link_role           text not null default 'viewer',
    link_token          text unique,
    viewers_can_comment boolean not null default true,
    thumbnail_rev       bigint not null default 0,
    field_clock         jsonb not null default '{}'::jsonb
);
create index on notes(workspace_id);
create index on notes(owner_id);

create table note_user_state (
    note_id             uuid not null references notes(note_id) on delete cascade,
    user_id             uuid not null references users(user_id) on delete cascade,
    favorite            boolean not null default false,
    last_opened_at_ms   bigint,
    field_clock         jsonb not null default '{}'::jsonb,
    primary key (note_id, user_id)
);

create table note_members (
    note_id         uuid not null references notes(note_id) on delete cascade,
    user_id         uuid not null references users(user_id) on delete cascade,
    role            text not null,
    added_by        uuid,
    added_at_ms     bigint not null,
    primary key (note_id, user_id)
);
create index on note_members(user_id);

-- Invitations d'adresses sans compte : converties en membres à l'inscription.
create table note_invites (
    note_id         uuid not null references notes(note_id) on delete cascade,
    email           text not null,
    role            text not null,
    invited_by      uuid,
    created_at_ms   bigint not null,
    primary key (note_id, email)
);

create table link_visits (
    note_id         uuid not null references notes(note_id) on delete cascade,
    user_id         uuid not null references users(user_id) on delete cascade,
    at_ms           bigint not null,
    primary key (note_id, user_id)
);
create index on link_visits(user_id);

create table access_requests (
    request_id      uuid primary key,
    note_id         uuid not null references notes(note_id) on delete cascade,
    user_id         uuid not null references users(user_id) on delete cascade,
    role            text not null,
    state           text not null,
    created_at_ms   bigint not null
);
create index on access_requests(note_id);

create table library_log (
    user_id         uuid not null references users(user_id) on delete cascade,
    seq             bigint not null,
    entity_type     text not null,
    entity_id       uuid not null,
    at_ms           bigint not null,
    primary key (user_id, seq)
);
create index on library_log(at_ms);

create table library_mutations (
    user_id         uuid not null references users(user_id) on delete cascade,
    mutation_id     uuid not null,
    result          jsonb not null,
    at_ms           bigint not null,
    primary key (user_id, mutation_id)
);

-- ---------------------------------------------------------------- journal d'ops

create table replicas (
    note_id         uuid not null references notes(note_id) on delete cascade,
    replica_id      int not null,
    device_id       uuid,
    user_id         uuid,
    last_seq        bigint not null default 0,
    last_counter    bigint not null default 0,
    created_at_ms   bigint not null,
    primary key (note_id, replica_id)
);
create unique index replicas_device on replicas(note_id, device_id) where device_id is not null;

-- Partitionné par hachage de note_id (ADR-010) : chaque partition garde des index compacts et
-- peut être déplacée ou vidée indépendamment.
create table note_ops (
    note_id         uuid not null,
    server_seq      bigint not null,
    replica_id      int not null,
    counter         bigint not null,
    seq             bigint not null,
    client_time_ms  bigint not null,
    server_time_ms  bigint not null,
    audio_time_ms   bigint,
    kind            smallint not null,
    neutral         boolean not null default false,
    body            bytea not null,
    primary key (note_id, server_seq),
    unique (note_id, replica_id, seq)
) partition by hash (note_id);

do $$
begin
    for i in 0..15 loop
        execute format('create table note_ops_p%s partition of note_ops for values with (modulus 16, remainder %s)', i, i);
    end loop;
end $$;

create table note_snapshots (
    note_id         uuid not null references notes(note_id) on delete cascade,
    up_to_seq       bigint not null,
    object_key      text not null,
    size_bytes      bigint not null,
    created_at_ms   bigint not null,
    primary key (note_id, up_to_seq)
);

-- ---------------------------------------------------------------- assets

create table assets (
    sha512          text primary key,
    size_bytes      bigint not null,
    mime            text not null,
    state           text not null,           -- uploading | available
    object_key      text not null,
    created_by      uuid,
    created_at_ms   bigint not null,
    available_at_ms bigint,
    unreferenced_since_ms bigint
);

create table asset_parts (
    sha512          text not null references assets(sha512) on delete cascade,
    part_no         int not null,
    size_bytes      bigint not null,
    object_key      text not null,
    primary key (sha512, part_no)
);

create table asset_refs (
    sha512          text not null references assets(sha512) on delete cascade,
    note_id         uuid not null references notes(note_id) on delete cascade,
    created_at_ms   bigint not null,
    primary key (sha512, note_id)
);
create index on asset_refs(note_id);

-- ---------------------------------------------------------------- miniatures, index, commentaires

create table thumbnails (
    note_id         uuid primary key references notes(note_id) on delete cascade,
    up_to_seq       bigint not null,
    object_key      text not null,
    mime            text not null,
    updated_at_ms   bigint not null
);

create table search_indexes (
    note_id         uuid not null references notes(note_id) on delete cascade,
    kind            text not null,
    up_to_seq       bigint not null,
    content         text not null,
    tsv             tsvector generated always as (to_tsvector('simple', content)) stored,
    updated_at_ms   bigint not null,
    primary key (note_id, kind)
);
create index on search_indexes using gin(tsv);

create table comments (
    note_id         uuid not null references notes(note_id) on delete cascade,
    comment_id      text not null,           -- "<replica>:<counter>" de l'op de création
    thread_id       text not null,
    author_user_id  uuid,
    text            text not null,
    anchor_summary  text not null,
    created_at_ms   bigint not null,
    resolved_at_ms  bigint,
    deleted         boolean not null default false,
    primary key (note_id, comment_id)
);

-- ---------------------------------------------------------------- tâches (IA, transcription, export…)

create table jobs (
    job_id          uuid primary key,
    queue           text not null,
    kind            text not null,
    user_id         uuid references users(user_id) on delete cascade,
    state           text not null,           -- queued | running | succeeded | failed | cancelled
    input           jsonb not null,
    result          jsonb,
    error           jsonb,
    progress        real,
    attempts        int not null default 0,
    run_after_ms    bigint not null,
    locked_by       text,
    locked_at_ms    bigint,
    created_at_ms   bigint not null,
    updated_at_ms   bigint not null
);
create index jobs_pending on jobs(queue, run_after_ms) where state = 'queued';
create index on jobs(user_id, kind);

create table job_events (
    job_id          uuid not null references jobs(job_id) on delete cascade,
    seq             int not null,
    type            text not null,
    data            jsonb not null,
    primary key (job_id, seq)
);

create table study_sessions (
    session_id      uuid primary key,
    user_id         uuid not null references users(user_id) on delete cascade,
    note_id         uuid not null,
    mode            text not null,
    state           text not null,
    answers         jsonb not null default '[]'::jsonb,
    created_at_ms   bigint not null,
    updated_at_ms   bigint not null
);

create table chat_threads (
    thread_id       uuid primary key,
    user_id         uuid not null references users(user_id) on delete cascade,
    scope           text not null,
    note_id         uuid,
    title           text not null default '',
    created_at_ms   bigint not null,
    updated_at_ms   bigint not null
);

create table chat_turns (
    thread_id       uuid not null references chat_threads(thread_id) on delete cascade,
    turn_index      int not null,
    role            text not null,
    content         jsonb not null,
    created_at_ms   bigint not null,
    primary key (thread_id, turn_index)
);

create table live_sessions (
    session_id      uuid primary key,
    user_id         uuid not null references users(user_id) on delete cascade,
    note_id         uuid not null,
    recording_id    text not null,
    language        text,
    state           text not null,
    segments        jsonb not null default '[]'::jsonb,
    created_at_ms   bigint not null,
    updated_at_ms   bigint not null
);

create table live_chunks (
    session_id      uuid not null references live_sessions(session_id) on delete cascade,
    chunk_index     int not null,
    start_ms        bigint not null,
    size_bytes      int not null,
    primary key (session_id, chunk_index)
);

-- ---------------------------------------------------------------- calendrier

create table calendar_connections (
    connection_id   uuid primary key,
    user_id         uuid not null references users(user_id) on delete cascade,
    provider        text not null,
    account_email   text not null default '',
    health          text not null default 'healthy',
    scopes          text not null default '',
    refresh_token_enc bytea,
    created_at_ms   bigint not null
);

create table calendar_links (
    user_id         uuid not null references users(user_id) on delete cascade,
    kind            text not null,           -- event | series
    key             text not null,
    target_id       uuid not null,
    primary key (user_id, kind, key)
);

create table manual_events (
    event_id        uuid primary key,
    user_id         uuid not null references users(user_id) on delete cascade,
    title           text not null,
    start_ms        bigint not null,
    end_ms          bigint not null,
    all_day         boolean not null default false,
    recurrence      text,
    rrule           text,
    created_at_ms   bigint not null,
    updated_at_ms   bigint not null
);

-- ---------------------------------------------------------------- modèles, galerie, divers

create table templates (
    template_id     uuid primary key,
    org_id          uuid references orgs(org_id) on delete cascade,
    title           text not null,
    category        text not null default 'general',
    preview_sha512  text,
    file_sha512     text not null,
    created_at_ms   bigint not null
);

create table gallery_items (
    item_id         uuid primary key,
    user_id         uuid not null references users(user_id) on delete cascade,
    note_id         uuid not null,
    title           text not null,
    snapshot_key    text not null,
    head_seq        bigint not null,
    state           text not null default 'published',
    reports         int not null default 0,
    created_at_ms   bigint not null
);

create table stickers (
    sticker_id      uuid primary key,
    user_id         uuid not null references users(user_id) on delete cascade,
    name            text not null,
    sha512          text not null,
    created_at_ms   bigint not null
);

create table support_requests (
    ticket_id       uuid primary key,
    user_id         uuid references users(user_id) on delete set null,
    category        text not null,
    message         text not null,
    attachments     jsonb not null default '[]'::jsonb,
    diagnostics     jsonb,
    created_at_ms   bigint not null
);

create table telemetry_events (
    id              bigserial primary key,
    event           jsonb not null,
    at_ms           bigint not null
);

create table releases (
    platform        text not null,
    version         text not null,
    notes           text not null,
    published_at_ms bigint not null,
    primary key (platform, version)
);

create table connected_apps (
    app_id          uuid primary key,
    user_id         uuid not null references users(user_id) on delete cascade,
    client_name     text not null,
    scopes          text not null,
    token_hash      bytea not null unique,
    created_at_ms   bigint not null,
    last_used_ms    bigint,
    revoked_at_ms   bigint
);

-- ---------------------------------------------------------------- rôle effectif (§7.1)

create function role_rank(r text) returns int language sql immutable as $$
    select case r when 'owner' then 3 when 'editor' then 2 when 'viewer' then 1 else 0 end
$$;

-- Rôle effectif d'un utilisateur sur une note : maximum du rôle explicite, du rôle hérité de
-- l'espace et du rôle du lien public (si l'utilisateur l'a ouvert et que l'organisation du
-- propriétaire autorise le partage par lien). Le propriétaire est toujours `owner`.
create function note_role(p_user uuid, p_note uuid) returns text language sql stable as $$
    with n as (select * from notes where note_id = p_note and purged_at_ms is null),
    cand as (
        select 'owner'::text as r from n where n.owner_id = p_user
        union all
        select nm.role from note_members nm where nm.note_id = p_note and nm.user_id = p_user
        union all
        select wm.role from n join workspaces w on w.workspace_id = n.workspace_id and w.deleted_at_ms is null
            join workspace_members wm on wm.workspace_id = n.workspace_id and wm.user_id = p_user
        union all
        select n.link_role from n
            join link_visits lv on lv.note_id = n.note_id and lv.user_id = p_user
            where n.link_scope = 'public'
              and not exists (
                  select 1 from org_members om join orgs o on o.org_id = om.org_id
                  where om.user_id = n.owner_id and om.state = 'active'
                    and coalesce((o.controls->>'link_sharing')::boolean, true) = false)
    )
    select r from cand order by role_rank(r) desc limit 1
$$;
