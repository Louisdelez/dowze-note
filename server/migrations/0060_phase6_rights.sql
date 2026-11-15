-- Phase 6 : service unique de droits. Chaque source (Stripe, App Store, Google Play, essai,
-- code, licence en volume, opérateur) écrit un « octroi » ; le serveur en déduit les droits
-- effectifs par utilisateur (`subscriptions`, relue par `entitlements::load`) et par
-- organisation (`orgs.plan`, `orgs.seats_max`, `orgs.billing_state`).

create table if not exists entitlement_grants (
    grant_id            uuid primary key,
    subject_kind        text not null check (subject_kind in ('user', 'org')),
    subject_id          uuid not null,
    plan                text not null references plans(plan),
    -- stripe | apple | google | trial | code | referral | license | operator | <magasin factice>
    source              text not null,
    -- Abonnement Stripe, originalTransactionId Apple, jeton d'achat Google, clé de licence…
    external_id         text not null,
    -- active | trialing | grace | past_due | on_hold | paused | pending | cancelled | expired
    -- | refunded | revoked | replaced
    state               text not null,
    period              text,
    product_id          text,
    seats               integer,
    auto_renew          boolean not null default true,
    starts_at_ms        bigint not null,
    renews_at_ms        bigint,
    expires_at_ms       bigint,
    grace_until_ms      bigint,
    cancel_at_ms        bigint,
    trial_ends_at_ms    bigint,
    environment         text,
    -- Horodatage du dernier événement appliqué (événements hors d'ordre ignorés).
    last_event_at_ms    bigint not null default 0,
    created_at_ms       bigint not null,
    updated_at_ms       bigint not null,
    unique (source, external_id)
);

create index if not exists entitlement_grants_subject on entitlement_grants (subject_kind, subject_id);

-- Historique des transitions (audit, assistance).
create table if not exists grant_transitions (
    id              bigserial primary key,
    grant_id        uuid not null references entitlement_grants(grant_id) on delete cascade,
    from_state      text,
    to_state        text not null,
    reason          text not null,
    at_ms           bigint not null
);

create index if not exists grant_transitions_grant on grant_transitions (grant_id, id);

-- Client chez le prestataire de paiement (Stripe) par utilisateur ou organisation.
create table if not exists billing_customers (
    subject_kind    text not null,
    subject_id      uuid not null,
    provider        text not null,
    customer_id     text not null,
    primary key (subject_kind, subject_id, provider),
    unique (provider, customer_id)
);

-- Identifiants opaques transmis aux magasins pour lier un achat au compte :
-- `appAccountToken` (StoreKit 2) et `obfuscatedAccountId` (Google Play).
create table if not exists billing_accounts (
    user_id             uuid primary key references users(user_id) on delete cascade,
    app_account_token   uuid not null unique,
    obfuscated_id       text not null unique
);

alter table subscriptions
    add column if not exists grant_id       uuid,
    add column if not exists grace_until_ms bigint;

alter table orgs
    add column if not exists billing_state      text not null default 'trialing',
    add column if not exists trial_ends_at_ms   bigint,
    add column if not exists plan_expires_at_ms bigint,
    -- auto : chaque membre actif ou invité occupe un siège ; manual : l'administrateur attribue.
    add column if not exists seat_mode          text not null default 'auto',
    -- {mode: none|google|microsoft|oidc, issuer, client_id, client_secret_enc (hex), domains:[…]}
    add column if not exists sso                jsonb not null default '{}'::jsonb,
    add column if not exists grant_id           uuid;

alter table org_members
    add column if not exists seat boolean not null default true;

-- Clés de licence (déploiement MDM) : tirent sur les sièges de l'organisation.
alter table org_licenses
    add column if not exists activations   integer not null default 0,
    add column if not exists expires_at_ms bigint,
    add column if not exists revoked_at_ms bigint;

create table if not exists license_activations (
    license_id      uuid not null references org_licenses(license_id) on delete cascade,
    user_id         uuid not null references users(user_id) on delete cascade,
    device_id       uuid,
    at_ms           bigint not null,
    primary key (license_id, user_id)
);

-- Ordre des plans : la licence perpétuelle (achat unique, sans IA) passe sous les abonnements
-- payants ; elle reste le repli quand un abonnement expire (écran 43 §7).
update plans set sort = 15 where plan = 'perpetual';
