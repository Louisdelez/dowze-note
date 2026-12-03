# Accord de traitement des données — établissements d'enseignement (modèle)

> Modèle du 14 novembre 2026, conforme dans sa structure à l'article 28 du RGPD, avec des clauses
> inspirées des pratiques FERPA / COPPA pour les établissements hors UE. **À faire valider par un
> juriste** ; les champs `<…>` sont à remplir. Une version anglaise des clauses essentielles suit
> en annexe C.

**Entre** l'établissement `<nom, adresse, représentant>` (« l'Établissement », responsable du
traitement) **et** `<raison sociale de l'éditeur de Dowze Note, adresse>` (« l'Éditeur », sous-traitant),
dans le cadre du contrat de licence `<référence, date>` (le « Contrat »).

## 1. Objet

L'Éditeur traite des données personnelles des élèves, enseignants et personnels de l'Établissement
(les « Utilisateurs ») uniquement pour fournir le service Dowze Note décrit en annexe A, sur
instruction documentée de l'Établissement. Le présent accord prévaut sur le Contrat pour tout ce
qui touche aux données personnelles.

## 2. Instructions et finalités

1. L'Éditeur ne traite les données que pour fournir, sécuriser et assister le service, et pour
   respecter ses obligations légales (pièces comptables).
2. **Interdictions** : aucune publicité ciblée ; aucun profilage à des fins commerciales ; aucune
   vente, location ou cession des données ; **aucune utilisation des données pour entraîner des
   modèles d'IA**, par l'Éditeur ou ses sous-traitants ; aucune constitution de profil d'élève
   hors du service.
3. L'Éditeur informe l'Établissement s'il estime qu'une instruction viole la réglementation.

## 3. Comptes gérés et paramètres de l'Établissement

1. Les comptes des Utilisateurs sont créés ou rattachés par l'Établissement (connexion unique
   OIDC de l'Établissement, clé de licence déployée par MDM, ou organisation déclarée
   « établissement scolaire »). Ces comptes sont dits **gérés**.
2. L'Établissement règle, depuis la console d'administration :
   * l'accès des élèves mineurs aux fonctions d'IA (`minor_ai`, **désactivé par défaut**) ;
   * l'accès aux fonctions d'IA pour tous (`controls.ai`) et à la galerie publique
     (`controls.gallery`) ;
   * la durée de conservation des comptes gérés après le départ d'un Utilisateur
     (`departed_member_retention_days`) ;
   * sur les appareils gérés, les clés MDM (`docs/mdm/`), dont `AiFeaturesAllowed` et
     `PurchasesAllowed`.
3. **Enfants de moins de 13 ans** : l'Établissement déclare avoir l'autorité nécessaire pour
   consentir au traitement pour le compte des parents dans le cadre scolaire (ou avoir recueilli
   leur consentement). L'Éditeur n'ouvre pas de compte personnel à un enfant de moins de 13 ans.
4. La galerie publique reste fermée aux moins de 16 ans, quels que soient les réglages.

## 4. Confidentialité et personnel

Les personnes autorisées à traiter les données sont soumises à une obligation de confidentialité
et formées. L'accès aux données des Utilisateurs par le personnel de l'Éditeur est limité à
l'assistance demandée et à la sécurité, et journalisé.

## 5. Sécurité (art. 32)

Mesures décrites en annexe B. L'Éditeur les maintient au moins à ce niveau pendant toute la durée
du Contrat.

## 6. Sous-traitants ultérieurs

L'Établissement autorise les sous-traitants de la liste annexée (`sous-traitants.md`).
L'Éditeur informe l'Établissement de tout ajout ou remplacement **30 jours** à l'avance ;
l'Établissement peut s'y opposer pour un motif raisonnable et, à défaut d'accord, résilier sans
pénalité. L'Éditeur impose à chaque sous-traitant des obligations équivalentes et reste
responsable de leur exécution.

## 7. Transferts hors de l'UE

Tout transfert repose sur une décision d'adéquation (dont le cadre UE–États-Unis de protection
des données pour les entités certifiées) ou sur les clauses contractuelles types de la Commission
européenne (module 3), complétées d'une évaluation des transferts tenue à disposition.

## 8. Droits des personnes et demandes de l'Établissement

1. L'Établissement répond aux demandes des Utilisateurs et des parents ; l'Éditeur l'assiste par
   des outils en libre-service :
   * **export** des données d'un Utilisateur géré : `POST /v1/orgs/{org}/members/{user}/export`,
     archive remise à l'administrateur demandeur (lien valable 7 jours) ;
   * **effacement** : `POST /v1/orgs/{org}/members/{user}/erase`, sessions révoquées
     immédiatement, effacement définitif après 30 jours (délai d'annulation d'une erreur), puis
     disparition des sauvegardes sous 35 jours ;
   * **journal** des actions d'administration (`audit_events`, export CSV) et des demandes
     relatives à chaque Utilisateur (`privacy_events`).
2. L'Éditeur transmet sans délai à l'Établissement toute demande reçue directement d'un
   Utilisateur géré ou d'un parent, sans y répondre lui-même sauf instruction.
3. **Correction** : les Utilisateurs corrigent leur profil eux-mêmes ; l'Établissement peut
   demander toute autre correction.

## 9. Violation de données

L'Éditeur notifie l'Établissement **dans les 48 heures** après avoir pris connaissance d'une
violation de données personnelles, avec la nature de la violation, les catégories et le nombre
approximatif de personnes et d'enregistrements concernés, les conséquences probables et les
mesures prises ou envisagées. Il fournit les informations complémentaires au fur et à mesure.

## 10. Audits

L'Éditeur met à disposition les informations nécessaires pour démontrer le respect du présent
accord (rapports de tests d'intrusion, certifications de l'hébergeur, registre des traitements)
et permet un audit sur place ou documentaire une fois par an, avec un préavis de 30 jours, aux
frais de l'Établissement sauf manquement constaté.

## 11. Durée et fin du contrat

1. Le présent accord suit la durée du Contrat.
2. À la fin du Contrat, l'Établissement dispose de **60 jours** pour exporter les données ; à
   l'issue de ce délai, l'Éditeur efface les comptes gérés et leurs contenus (cascade décrite dans
   `README.md` §2) et le confirme par écrit. Les comptes que des Utilisateurs auraient
   transformés en comptes personnels, avec leur accord, sont exclus `<À DÉCIDER : autoriser ou
   non cette bascule>`.
3. Seules les pièces comptables et le journal pseudonyme des demandes sont conservés, pour leur
   durée légale.

## 12. Responsabilité, droit applicable

`<À DÉCIDER : renvoi aux clauses du Contrat ; droit français ; juridiction>`.

---

### Annexe A — Description du traitement

| Élément | Contenu |
|---|---|
| Personnes concernées | élèves (y compris mineurs), enseignants, personnels de l'Établissement |
| Catégories de données | compte (e-mail, nom, langue, fuseau, tranche d'âge), contenus (notes, encre, texte, images, PDF, audio, commentaires), appareils et sessions, usage des fonctions IA si activées, calendrier si connecté, appartenance à l'organisation et journal d'administration |
| Données sensibles | aucune attendue ; l'Établissement s'engage à ne pas imposer leur saisie |
| Opérations | hébergement, synchronisation, partage, recherche, transcription, génération IA à la demande, sauvegarde, assistance |
| Durée | durée du Contrat + 60 jours ; durées détaillées dans `README.md` §4 |
| Localisation | hébergement `<UE>` ; IA : Anthropic (États-Unis) si activée |

### Annexe B — Mesures de sécurité

* Chiffrement des échanges (TLS 1.2+) ; jetons de calendrier et liens ICS chiffrés
  (AES-256-GCM) ; mots de passe en empreinte Argon2 ; jetons de session signés et révocables.
* Contrôle d'accès par rôle dans les organisations ; connexion unique OIDC imposable par
  l'Établissement ; journal d'audit.
* Séparation des environnements ; secrets dans un coffre ; aucune donnée réelle en test.
* Sauvegardes chiffrées, 35 jours, restauration testée chaque trimestre, rejeu des effacements
  après restauration (`sauvegardes.md`).
* Limitation de débit, mises à jour de sécurité, revue des dépendances (licences permissives,
  avis de sécurité).
* Effacement en cascade vérifié par des tests automatiques (`server/tests/compliance.rs`).

### Annexe C — Key clauses (English)

* **Purpose limitation**: the Publisher processes Users' personal data solely to provide, secure
  and support Dowze Note on the School's documented instructions; no targeted advertising, no
  commercial profiling, no sale of data, **no use of data to train AI models**.
* **School official**: for schools subject to FERPA, the Publisher acts as a "school official"
  with a legitimate educational interest, under the School's direct control regarding the use and
  maintenance of education records, and does not re-disclose them except as instructed.
* **Children under 13**: the School confirms it may consent on behalf of parents for school use
  (COPPA school authorisation) or has obtained parental consent; no personal accounts are opened
  for children under 13.
* **Managed accounts and settings**: AI for minors is off by default; the School controls AI,
  gallery access, retention after departure, and device policies (MDM).
* **Requests**: self-service export and erasure of managed accounts; erasure is final after
  30 days and leaves backups within 35 days.
* **Sub-processors**: listed in the annex; 30 days' notice of changes with a right to object.
* **Breach notification**: within 48 hours of becoming aware.
* **End of contract**: 60 days to export, then erasure of managed accounts with written
  confirmation.
