# Architecture

Monolithe modulaire. Le moteur Rust est la **source de vérité** ; l'interface présente l'état et collecte les intentions du joueur.

```mermaid
flowchart LR
    subgraph UI["apps/desktop (React + TS strict)"]
        R[Écrans React] --> C[EngineClient]
        R --> Q["packages/qte (Phaser)"]
    end
    C -- "Tauri IPC (desktop)" --> T["src-tauri"]
    C -- "HTTP 127.0.0.1 (dev / E2E)" --> B["simulation-cli serve"]
    T --> A["crates/game-api"]
    B --> A
    A --> S["crates/simulation (Engine)"]
    A --> P["crates/persistence (SQLite)"]
    S --> D["crates/domain (types + contrats)"]
    P --> D
    S --> G[("game-data/*.json (embarqué, ou dossier + manifest.json ; injecté dans Engine)")]
    D -. ts-rs .-> K["packages/game-contracts (types TS générés)"]
```

| Module | Rôle | Dépendances |
|---|---|---|
| `fl-domain` | Types métier et contrats IPC, génération TS | serde, ts-rs |
| `fl-simulation` | Monde, calendrier, match, interventions, entraînement, narration, commandes, vues | domain |
| `fl-persistence` | Sauvegardes SQLite | domain, simulation, rusqlite, sha2 |
| `fl-game-api` | Couche applicative : route commandes de jeu / persistance, sauvegarde auto | les trois |
| `fl-simulation-cli` | `football-legacy-sim` : simulation headless, équilibrage, pont HTTP | game-api, tiny_http |
| `fl-desktop` | Shell Tauri 2 desktop et Android ([ANDROID.md](ANDROID.md)) | game-api, tauri |
| `@fl/game-contracts` | Types TS générés depuis Rust | — |
| `@fl/qte` | Logique de mesure QTE (pure) + rendu Phaser | phaser |
| `@fl/desktop` | Application React | les deux paquets |

Les « engines » demandés dans le cahier des charges sont des **modules** du crate `fl-simulation` (pas des crates) : `training` (Player/Training), `career` (Career), `match_engine` + `intervention` (Match, QTE Resolution), `calendar` (Competition), `worldgen` (World), `narrative` (Narrative + Relationship). Les modules Transfer, Contract, National Team, Economy et Legacy arriveront avec leurs versions de roadmap. Voir [ADR-0002](adr/0002-crates-and-modules.md).

## Règles
- Aucune règle métier en TypeScript : l'UI envoie des **mesures brutes** de QTE, le moteur calcule la qualité.
- Moteur déterministe : pas d'horloge, pas de RNG global, sous-flux dérivés (voir [ADR-0003](adr/0003-determinism.md)).
- Données embarquées à la compilation → jeu 100 % hors ligne.
- Une seule API (`GameApi`) pour Tauri et pour le pont de développement ([ADR-0004](adr/0004-dev-bridge.md)).
- Commandes atomiques : une commande de jeu qui échoue laisse l'état et le journal inchangés ; une panique du moteur est contenue par `GameApi` et renvoyée en erreur `internal`, la partie reste jouable ([ADR-0003](adr/0003-determinism.md)).
