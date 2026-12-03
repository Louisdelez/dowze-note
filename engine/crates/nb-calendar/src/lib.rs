//! # nb-calendar — calendrier de Dowze Note (phase 5)
//!
//! Crate pure (aucune E/S ; l'heure courante est toujours passée en paramètre), compilable pour
//! `wasm32-unknown-unknown`, partagée par `nb-app` (toutes les coquilles) et par le serveur
//! (`server/src/calsync`).
//!
//! | Module | Rôle | Spécification |
//! |---|---|---|
//! | [`time`] | fuseaux (IANA via `chrono-tz`, noms Windows, préfixes Mozilla), trous et chevauchements d'heure d'été | RFC 5545 §3.3.5 |
//! | [`rrule`] | récurrences `RRULE` (FREQ, INTERVAL, COUNT, UNTIL, BYDAY rangés, BYMONTHDAY, BYMONTH, BYYEARDAY, BYSETPOS, BYHOUR, BYMINUTE, WKST) | RFC 5545 §3.3.10 |
//! | [`model`] | événements (cours, examens, échéances, réunions), RDATE / EXDATE / exceptions, occurrences, cours | écran 49 |
//! | [`ics`] | lecture ICS permissive, écriture, règles de l'URL de flux et de récupération | écran 49 §4.3 |
//! | [`providers`] | ressources Google Calendar v3 et Microsoft Graph → événements | api-serveur §16 |
//! | [`agenda`] | état persisté (`calendar`), bloc « À venir », vue par jour, groupes, formulaire d'ajout | écran 49 §4.4–4.5, etats-ui §5.1 |
//! | [`reminder`] | carte de rappel avant réunion (60 s, 3 min, 10 s, 15 s, collisions) | écran 46 §4.4 |
//! | [`notes`] | un dossier par série ou cours, une note par occurrence, règles de nommage | écran 49 §7 |
//! | [`syllabus`] | import de syllabus : requête, échecs, relecture, cours et examens | écran 50, etats-ui §5.2 |
//! | [`api`] | requêtes et réponses du serveur, sans E/S | api-serveur §16 |

pub mod agenda;
pub mod api;
pub mod ics;
pub mod model;
pub mod notes;
pub mod providers;
pub mod reminder;
pub mod rrule;
pub mod syllabus;
pub mod time;

pub use chrono_tz::Tz;
pub use model::{Course, Event, EventKind, EventTime, Occurrence, Override, Persona, Response, SourceKind};
pub use rrule::RRule;
pub use time::Zone;
