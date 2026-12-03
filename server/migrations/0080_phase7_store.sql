-- Phase 7 : exigences des magasins (Sign in with Apple, signalement des réponses de l'IA).

-- Sign in with Apple : jeton de rafraîchissement (chiffré AES-256-GCM avec DOWZE_NOTE_DATA_KEY),
-- identifiant client qui l'a obtenu (Services ID du Web ou identifiant de l'app), relais privé.
-- Le jeton sert uniquement à la révocation (`/auth/revoke`) exigée à la suppression du compte.
alter table federated_identities
    add column if not exists refresh_token_enc bytea,
    add column if not exists token_client_id   text,
    add column if not exists private_email     boolean not null default false,
    add column if not exists email_disabled    boolean not null default false;

-- Signalements de réponses de l'IA (règlement Google Play sur l'IA générative).
create table if not exists ai_reports (
    report_id       uuid primary key,
    user_id         uuid not null references users(user_id) on delete cascade,
    -- chat | job
    target_kind     text not null,
    -- chat : fil ; job : tâche Learn
    target_id       uuid not null,
    -- chat : rang du tour signalé (réponse de l'assistant)
    turn_index      integer,
    reason          text not null,
    comment         text,
    -- extrait de la réponse au moment du signalement (modération même si le fil est supprimé)
    excerpt         text not null default '',
    -- open | reviewed | dismissed
    state           text not null default 'open',
    created_at_ms   bigint not null,
    reviewed_at_ms  bigint
);

create unique index if not exists ai_reports_once on ai_reports (user_id, target_kind, target_id, coalesce(turn_index, -1));
create index if not exists ai_reports_state on ai_reports (state, created_at_ms);
