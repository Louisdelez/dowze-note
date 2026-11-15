-- Fuseau propre d'un événement manuel (TZID IANA envoyé par l'app) : la récurrence est
-- développée dans ce fuseau partout ; à défaut, dans celui du compte.
alter table manual_events add column if not exists tzid text;
