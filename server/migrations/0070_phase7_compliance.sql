-- Phase 7 : conformité (RGPD, données d'élèves). Voir server/src/compliance.rs et docs/conformite/.

-- Âge déclaré (tranche, pas de date de naissance) et nature du compte.
--   age_band : adult | minor (sous l'âge du consentement numérique) | child (moins de 13 ans)
--   account_kind : personal | managed (créé ou rattaché par un établissement : SSO, licence)
alter table users
    add column if not exists age_band           text,
    add column if not exists age_declared_at_ms bigint,
    add column if not exists account_kind       text not null default 'personal';

-- Établissement scolaire : comptes gérés, IA coupée par défaut pour les mineurs.
alter table orgs
    add column if not exists education boolean not null default false;

-- Journal de confidentialité (responsabilité, article 5.2 RGPD) : conservé après la
-- suppression d'un compte, sans donnée personnelle (identifiant pseudonyme seulement).
create table if not exists privacy_events (
    event_id    bigserial primary key,
    user_id     uuid not null,
    kind        text not null,
    actor       text not null,
    detail      jsonb not null default '{}'::jsonb,
    at_ms       bigint not null
);

create index if not exists privacy_events_user on privacy_events (user_id, event_id);
create index if not exists privacy_events_kind on privacy_events (kind, at_ms);
