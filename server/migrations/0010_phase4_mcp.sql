-- Phase 4 : connecteur MCP (OAuth 2.1 avec enregistrement dynamique des clients, RFC 7591),
-- importations YouTube et conversions Office.

create table mcp_clients (
    client_id       text primary key,
    client_name     text not null,
    redirect_uris   jsonb not null,
    created_at_ms   bigint not null
);

-- Demandes d'autorisation en attente de consentement (page d'autorisation → application
-- Dowze Note ou lien par e-mail).
create table mcp_auth_requests (
    request_id      uuid primary key,
    client_id       text not null references mcp_clients(client_id) on delete cascade,
    redirect_uri    text not null,
    code_challenge  text not null,
    scope           text not null,
    state           text,
    user_id         uuid references users(user_id) on delete cascade,
    decided         boolean not null default false,
    expires_at_ms   bigint not null
);

alter table connected_apps add column client_id text;
alter table connected_apps add column refresh_hash bytea unique;
alter table connected_apps add column expires_at_ms bigint;
