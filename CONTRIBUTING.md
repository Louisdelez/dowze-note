# Contribuer à Dowze Note

**Français** | [English](CONTRIBUTING.en.md) | [简体中文](CONTRIBUTING.zh-CN.md)

Merci de votre intérêt ! Dowze Note est publié sous licence MIT ; en proposant une contribution, vous acceptez
qu'elle soit publiée sous cette même licence.

## Règles du projet

1. **100 % Rust.** Pas de Swift, Kotlin, Java ni JavaScript applicatif écrit à la main. Les seules
   exceptions sont du code tiers déjà publié (par exemple la classe Java de Slint) et les petits fichiers
   `.mjs` de démarrage du Web.
2. **Salle blanche.** N'ajoutez aucun code, image, texte, modèle de page ou autocollant provenant d'une
   autre application de prise de notes, ni de documents issus de leur décompilation. Écrivez vos propres
   textes et dessinez vos propres ressources.
3. **La logique va dans `engine/crates/nb-app`**, pas dans les applications. Une nouvelle fonction se
   traduit par des variantes de `Command` / `Reply` documentées dans `engine/crates/nb-app/README.md`.
4. **Compatibilité du protocole** (`nb-proto`) et du modèle (`nb-model`) : les nouvelles variantes vont
   à la fin des énumérations ; un changement incompatible augmente `PROTOCOL_VERSION`.
5. **Tous les textes visibles passent par `nb-i18n`** (catalogues Fluent dans `engine/crates/nb-i18n/locales`).
   Ajoutez au minimum le français et l'anglais.
6. **Dépendances à licence permissive uniquement** (MIT, Apache-2.0, BSD, ISC, Zlib, OFL pour les polices).
7. **Aucun secret dans le dépôt** : clés d'API, identifiants et certificats viennent des variables
   d'environnement.
8. **Documentation trilingue.** Le français est la langue de référence. Les traductions anglaise et
   chinoise sont rangées à côté des README et de CONTRIBUTING (`README.en.md`, `README.zh-CN.md`,
   `CONTRIBUTING.en.md`, `CONTRIBUTING.zh-CN.md`) ou dans `docs/en/` et `docs/zh-CN/`. Toute
   modification d'un document français doit être reportée dans ses traductions, ou clairement
   signalée comme non encore traduite dans la demande de fusion. Les documents de
   `docs/conformite/` et `docs/publication/` ne sont disponibles qu'en français.

## Avant d'ouvrir une demande de fusion

```bash
cd engine && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings
cargo check -p nb-app --target wasm32-unknown-unknown
```

et, selon ce que vous avez touché, les tests de l'application concernée (`apps/*/README.md`) et du serveur
(`server/README.md`). Joignez une capture d'écran pour tout changement visible.

## Signaler un problème

Ouvrez une *issue* en précisant la plateforme, la version, les étapes pour reproduire, et ce que vous
attendiez. Pour une faille de sécurité, n'ouvrez pas d'issue publique : contactez les mainteneurs en privé.
