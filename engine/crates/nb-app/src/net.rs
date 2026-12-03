//! Calendrier et abonnement pilotés par [`AppCore`] : les contrôleurs sans E/S
//! ([`crate::calendar::CalendarController`], [`crate::billing::BillingController`]) vivent dans le
//! cœur, et leurs requêtes HTTP passent par une seule file, la même pour toutes les coquilles.
//!
//! | Étape | Coquille |
//! |---|---|
//! | 1 | `Command::Calendar(..)` / `Command::Billing(..)` → `Reply::Calendar(..)` / `Reply::Billing(..)` (ouvrir une URL, action du magasin, note à ouvrir…) |
//! | 2 | après chaque commande et à chaque `Tick` : `Command::TakeNetRequests` → `Reply::NetRequests(Vec<NetRequestRecord>)` (ou `AppCore::take_net_requests`) |
//! | 3 | exécuter chaque requête : `path` relatif à l'URL de la synchronisation avec son jeton (`Authorization: Bearer`) et les `headers` donnés, sauf `external` (URL absolue d'un flux ICS, sans jeton) |
//! | 4 | `Command::NetResponse { id, status, body, content_type }` (`status = 0` : échec réseau) → réponse du contrôleur concerné |
//! | 5 | relire les vues : `AppCore::calendar_view(now)`, `AppCore::billing_view(now)` (notes possédées comptées par le cœur), avis `take_calendar_notices` |
//!
//! `SyncConfigure` active les requêtes au serveur des deux contrôleurs (URL non vide) ; `Tick`
//! fait avancer la carte de rappel du calendrier.

use std::collections::BTreeMap;

use crate::api::{AppCore, Reply};

/// Origine d'une requête.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum NetSource {
    Calendar,
    Billing,
    /// Synchronisation : relecture de la bibliothèque (`GET /v1/library`), rattrapage d'un
    /// journal (`GET /v1/notes/{id}/log`).
    Sync,
}

/// Requête HTTP à exécuter par la coquille.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetRequestRecord {
    /// Identifiant à rendre dans `Command::NetResponse`.
    pub id: u64,
    pub source: NetSource,
    pub method: String,
    /// Chemin relatif au serveur Dowze Note (`/v1/…`), ou URL absolue si `external`.
    pub path: String,
    pub body: Option<Vec<u8>>,
    /// Type du corps (`application/json` par défaut quand `body` est présent).
    pub content_type: Option<String>,
    /// Flux ICS lu par le client : URL absolue, sans jeton, au plus 5 redirections https, 20 s,
    /// 5 Mo.
    pub external: bool,
    /// En-têtes supplémentaires à envoyer (`Range` des téléchargements d'assets par morceaux).
    pub headers: Vec<(String, String)>,
}

/// Table des requêtes en vol (identifiants globaux → contrôleur et identifiant local).
#[derive(Default)]
pub struct NetRouter {
    next: u64,
    routes: BTreeMap<u64, (NetSource, u64)>,
    /// Requêtes au serveur permises (compte connecté).
    pub server_enabled: bool,
    #[cfg_attr(not(feature = "calendar"), allow(dead_code))]
    last_reminder_ms: i64,
}

impl NetRouter {
    fn route(&mut self, source: NetSource, inner: u64) -> u64 {
        self.next += 1;
        self.routes.insert(self.next, (source, inner));
        self.next
    }
}

/// Période de la carte de rappel quand rien n'est prévu plus tôt.
#[cfg(feature = "calendar")]
const REMINDER_PERIOD_MS: i64 = 30_000;

impl AppCore {
    /// Requêtes HTTP en attente du calendrier et de l'abonnement (vidées).
    pub fn take_net_requests(&mut self) -> Vec<NetRequestRecord> {
        #[allow(unused_mut)]
        let mut out = Vec::new();
        for r in self.sync.take_requests() {
            let id = self.net.route(NetSource::Sync, r.id);
            out.push(NetRequestRecord { id, source: NetSource::Sync, method: r.method, path: r.path, body: r.body, content_type: r.content_type, external: false, headers: r.headers });
        }
        #[cfg(feature = "calendar")]
        if let Some(c) = self.calendar.as_mut() {
            for r in c.take_requests() {
                let id = self.net.route(NetSource::Calendar, r.id);
                out.push(NetRequestRecord { id, source: NetSource::Calendar, method: r.http.method, path: r.http.path, body: r.http.body, content_type: r.http.content_type, external: r.external, headers: Vec::new() });
            }
        }
        #[cfg(feature = "billing")]
        if let Some(b) = self.billing.as_mut() {
            for r in b.take_requests() {
                let id = self.net.route(NetSource::Billing, r.id);
                let content_type = r.body.as_ref().map(|_| "application/json".to_string());
                out.push(NetRequestRecord { id, source: NetSource::Billing, method: r.method, path: r.path, body: r.body, content_type, external: false, headers: Vec::new() });
            }
        }
        out
    }

    /// Réponse d'une requête de [`AppCore::take_net_requests`].
    pub(crate) fn net_response(&mut self, id: u64, status: u16, body: Vec<u8>, content_type: Option<String>) -> Reply {
        let Some((source, inner)) = self.net.routes.remove(&id) else { return Reply::Error { message: "réponse inconnue".into() } };
        let _ = (inner, &body, &content_type);
        match source {
            NetSource::Sync => {
                self.sync.http_response(&self.lib.store, inner, status, body, crate::now_ms());
                Reply::Ok
            }
            #[cfg(feature = "calendar")]
            NetSource::Calendar => self.calendar_command(crate::calendar::CalendarCommand::HttpResponse { id: inner, status, body, content_type }),
            #[cfg(feature = "billing")]
            NetSource::Billing => self.billing_command(crate::billing::BillingCommand::HttpResponse { id: inner, status, body }),
            #[allow(unreachable_patterns)]
            _ => {
                let _ = status;
                Reply::Error { message: "fonction non disponible".into() }
            }
        }
    }

    /// Compte connecté ou non (`SyncConfigure`) : requêtes au serveur des contrôleurs.
    pub(crate) fn net_server(&mut self, enabled: bool) {
        if self.net.server_enabled == enabled {
            return;
        }
        self.net.server_enabled = enabled;
        #[cfg(feature = "calendar")]
        if self.calendar.is_some() {
            self.calendar_command(crate::calendar::CalendarCommand::SetServerEnabled { enabled });
        }
        #[cfg(feature = "billing")]
        if self.billing.is_some() {
            self.billing_command(crate::billing::BillingCommand::SetServerEnabled { enabled });
        }
    }

    /// Horloge (`Tick`) : carte de rappel du calendrier à son échéance.
    pub(crate) fn net_tick(&mut self, now_ms: i64) {
        #[cfg(feature = "calendar")]
        if let Some(c) = self.calendar.as_ref() {
            let due = c.next_wake_ms().map_or(now_ms - self.net.last_reminder_ms >= REMINDER_PERIOD_MS, |w| now_ms >= w || now_ms - self.net.last_reminder_ms >= REMINDER_PERIOD_MS);
            if due {
                self.net.last_reminder_ms = now_ms;
                self.calendar_command(crate::calendar::CalendarCommand::ReminderTick);
            }
        }
        let _ = now_ms;
    }

    /// Notes possédées (portes de l'offre : `Gate::CreateNotes`, `Gate::RestoreNotes`).
    pub fn owned_note_count(&self) -> i64 {
        self.lib.owned_note_count()
    }
}

#[cfg(feature = "calendar")]
impl AppCore {
    fn calendar_ctl(&mut self) -> &mut crate::calendar::CalendarController {
        if self.calendar.is_none() {
            let mut c = crate::calendar::CalendarController::load(&self.lib.store);
            if self.net.server_enabled {
                c.dispatch(&mut self.lib, crate::calendar::CalendarCommand::SetServerEnabled { enabled: true }, crate::now_ms());
            }
            self.calendar = Some(c);
        }
        self.calendar.as_mut().expect("calendrier")
    }

    /// `Command::Calendar`.
    pub(crate) fn calendar_command(&mut self, cmd: crate::calendar::CalendarCommand) -> Reply {
        let now = crate::now_ms();
        self.calendar_ctl();
        let c = self.calendar.as_mut().expect("calendrier");
        Reply::Calendar(c.dispatch(&mut self.lib, cmd, now))
    }

    /// Modèle de vue du calendrier (bloc « À venir », cours, carte de rappel, syllabus).
    pub fn calendar_view(&mut self, now_ms: i64) -> crate::calendar::CalendarView {
        self.calendar_ctl().view(now_ms)
    }

    /// Avis du calendrier (vidés).
    pub fn take_calendar_notices(&mut self) -> Vec<crate::calendar::CalendarNotice> {
        self.calendar.as_mut().map(|c| c.take_notices()).unwrap_or_default()
    }
}

#[cfg(feature = "billing")]
impl AppCore {
    fn billing_ctl(&mut self) -> &mut crate::billing::BillingController {
        if self.billing.is_none() {
            let mut b = crate::billing::BillingController::load(&self.lib.store);
            if self.net.server_enabled {
                b.dispatch(&self.lib.store, crate::billing::BillingCommand::SetServerEnabled { enabled: true }, crate::now_ms());
            }
            self.billing = Some(b);
        }
        self.billing.as_mut().expect("abonnement")
    }

    /// `Command::Billing`.
    pub(crate) fn billing_command(&mut self, cmd: crate::billing::BillingCommand) -> Reply {
        let now = crate::now_ms();
        self.billing_ctl();
        let b = self.billing.as_mut().expect("abonnement");
        Reply::Billing(b.dispatch(&self.lib.store, cmd, now))
    }

    /// Modèle de vue de l'offre, avec les notes possédées de la bibliothèque.
    pub fn billing_view(&mut self, now_ms: i64) -> crate::billing::BillingView {
        let owned = self.lib.owned_note_count();
        self.billing_ctl().view(owned, now_ms)
    }

    /// Offre à proposer pour une incitation (identifiant et nom localisé), depuis l'offre en
    /// cours.
    pub fn billing_upgrade_for(&mut self, d: &crate::billing::Decision) -> Option<crate::billing::PlanName> {
        self.billing_ctl().upgrade_for(d)
    }

    /// Décision d'accès ; pour `CreateNotes` et `RestoreNotes`, `owned` est remplacé par le
    /// décompte de la bibliothèque.
    pub fn billing_check(&mut self, gate: crate::billing::Gate) -> crate::billing::Decision {
        use crate::billing::Gate;
        let owned = self.lib.owned_note_count();
        let gate = match gate {
            Gate::CreateNotes { count, .. } => Gate::CreateNotes { count, owned },
            Gate::RestoreNotes { count, .. } => Gate::RestoreNotes { count, owned },
            g => g,
        };
        self.billing_ctl().check(&gate)
    }
}

#[cfg(all(test, feature = "billing", feature = "calendar"))]
mod tests {
    use super::*;
    use crate::api::Command;
    use crate::billing::{BillingCommand as B, BillingReply, PurchaseState, StoreKind, StoreResult};
    use serde_json::json;

    fn requests(core: &mut AppCore) -> Vec<NetRequestRecord> {
        match core.dispatch(Command::TakeNetRequests) {
            Reply::NetRequests(r) => r,
            other => panic!("{other:?}"),
        }
    }

    fn respond(core: &mut AppCore, reqs: &[NetRequestRecord], path: &str, status: u16, body: serde_json::Value) -> Reply {
        let r = reqs.iter().find(|r| r.path == path).unwrap_or_else(|| panic!("pas de requête {path} : {reqs:?}"));
        core.dispatch(Command::NetResponse { id: r.id, status, body: serde_json::to_vec(&body).unwrap(), content_type: Some("application/json".into()) })
    }

    #[test]
    fn billing_and_calendar_are_driven_through_app_core() {
        let mut core = AppCore::in_memory().unwrap();
        assert!(requests(&mut core).is_empty());
        assert_eq!(core.dispatch(Command::Billing(B::SetStore { store: StoreKind::AppStore, products: vec![] })), Reply::Billing(BillingReply::Ok));
        core.net_server(true);
        let reqs = requests(&mut core);
        assert!(reqs.iter().all(|r| r.source == NetSource::Billing && !r.external));
        respond(&mut core, &reqs, "/v1/me/entitlements", 200, json!({ "plan": "free", "paid": false, "limits": { "max_notes": 5 } }));
        respond(&mut core, &reqs, "/v1/billing/account-token", 200, json!({ "app_account_token": "T", "obfuscated_account_id": "O" }));
        // StoreKit 1 : le cœur fait l'appel ; « Vérification… » entre-temps.
        core.dispatch(Command::Billing(B::StoreResult { result: StoreResult::AppStoreTransaction { transaction_id: "42".into() } }));
        assert_eq!(core.billing_view(0).purchase, PurchaseState::Verifying);
        let reqs = requests(&mut core);
        assert_eq!(reqs.len(), 1);
        assert_eq!(reqs[0].content_type.as_deref(), Some("application/json"));
        let r = respond(&mut core, &reqs, "/v1/billing/apple/transactions", 200, json!({ "entitlements": { "plan": "study", "paid": true, "plan_source": "apple" } }));
        assert_eq!(r, Reply::Billing(BillingReply::Ok));
        assert_eq!(core.billing_view(0).purchase, PurchaseState::Succeeded { plan: "study".into() });
        // Réponse inconnue ou rejouée : refusée.
        assert!(matches!(core.dispatch(Command::NetResponse { id: reqs[0].id, status: 200, body: vec![], content_type: None }), Reply::Error { .. }));

        // Notes possédées comptées par le cœur (corbeille comprise).
        core.dispatch(Command::CreateNote);
        let Reply::Created { id } = core.dispatch(Command::CreateNote) else { panic!() };
        core.dispatch(Command::TrashNote { id });
        assert_eq!(core.owned_note_count(), 2);
        assert_eq!(core.billing_view(0).plan, crate::billing::plan_view(&core.billing.as_ref().unwrap().entitlements, &core.billing.as_ref().unwrap().policies(), 2, 0));

        // Calendrier : créé au premier usage avec le serveur déjà actif ; ses requêtes passent par
        // la même file.
        core.dispatch(Command::Calendar(crate::calendar::CalendarCommand::Refresh));
        let reqs = requests(&mut core);
        assert!(!reqs.is_empty() && reqs.iter().all(|r| r.source == NetSource::Calendar), "{reqs:?}");
        for r in &reqs {
            let reply = core.dispatch(Command::NetResponse { id: r.id, status: 0, body: vec![], content_type: None });
            assert!(matches!(reply, Reply::Calendar(_)), "{reply:?}");
        }
        let _ = core.calendar_view(crate::now_ms());
        assert_eq!(core.dispatch(Command::Tick { now_ms: crate::now_ms() }), Reply::Ok);
    }
}
