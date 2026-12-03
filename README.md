# Football Legacy

Jeu de simulation de carrière de football : un RPG où tu incarnes ton propre joueur, de 13 ans en club amateur jusqu'à la retraite.

> Chaque joueur commence avec un rêve. Chaque décision façonne sa carrière. Chaque carrière écrit une histoire différente.

**État : V0.1, vertical slice.** Une carrière U14 jouable sur plusieurs saisons dans une ligue régionale fictive de 4 clubs, avec entraînement hebdomadaire, événements narratifs à conséquences, matchs simulés et interventions en QTE, puis sauvegarde et chargement. Détail dans [docs/project/PROJECT_STATUS.md](docs/project/PROJECT_STATUS.md).

## Démarrer

Prérequis : Rust ≥ 1.80, Node 22, pnpm 10. Pour l'application desktop sous Linux, il faut aussi `libwebkit2gtk-4.1-dev` et les dépendances listées dans la [documentation Tauri](https://tauri.app/start/prerequisites/).

```bash
pnpm install

# Jouer dans le navigateur (moteur Rust derrière un pont HTTP local)
pnpm bridge      # terminal 1 : football-legacy-sim serve sur 127.0.0.1:7878
pnpm dev         # terminal 2 : http://localhost:5173

# Application desktop (Tauri 2)
pnpm --filter @fl/desktop tauri dev
```

## Simulation headless

```bash
cargo run --release -p fl-simulation-cli -- match --seed 42
cargo run --release -p fl-simulation-cli -- career --seed 7 --seasons 3
cargo run --release -p fl-simulation-cli -- balance-report --matches 3000 --careers 200
cargo run --release -p fl-simulation-cli -- benchmark --careers 200
cargo run --release -p fl-simulation-cli -- replay-check --seed 7
cargo run --release -p fl-simulation-cli -- validate-data
```

## Tests

```bash
cargo test                       # unitaires, intégration, property-based (proptest)
pnpm -r typecheck && pnpm -r lint && pnpm -r test
pnpm e2e                         # Playwright contre le vrai moteur
```

## Organisation

| Dossier | Contenu |
|---|---|
| `crates/domain` | Modèle de domaine et contrats IPC (types TS générés) |
| `crates/simulation` | Moteur déterministe : monde, match, QTE, progression, narration |
| `crates/persistence` | Sauvegardes SQLite |
| `crates/game-api` | Couche applicative partagée par Tauri et le pont HTTP |
| `crates/simulation-cli` | `football-legacy-sim` |
| `apps/desktop` | UI React/TypeScript + shell Tauri |
| `packages/qte` | QTE (logique pure + rendu Phaser) |
| `packages/game-contracts` | Types TypeScript générés depuis Rust |
| `game-data` | Données fictives, événements, équilibrage, textes fr/en |
| `docs` | Vision, game design, architecture, ADR, backlog, qualité, manuels |
| `.claude` | Agents spécialisés, skills (dont `continuous-game-improvement`), hooks |

Toutes les données (clubs, joueurs, compétitions) sont fictives. Licence : MIT.
