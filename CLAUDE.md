# Football Legacy — règles permanentes

RPG de carrière de footballeur (13 ans → retraite). Moteur Rust = source de vérité ; UI React/TS ; QTE Phaser ; shell Tauri 2 ; sauvegardes SQLite ; données JSON.

## Commandes
- Tests Rust : `cargo test` · lint : `cargo clippy --all-targets -- -D warnings` · format : `cargo fmt --all`
- Front : `pnpm -r typecheck && pnpm -r lint && pnpm -r test`
- E2E : `pnpm e2e` (lance le pont `football-legacy-sim serve` + Vite)
- E2E en local ou dans un worktree : `pnpm e2e:local [tests/x.spec.ts]` (ports libres, serveurs jamais réutilisés, `target/` du worktree, journal dans `target/e2e-logs/`)
- Données : `cargo run -p fl-simulation-cli -- validate-data`
- Équilibrage : `cargo run --release -p fl-simulation-cli -- balance-report` (doit finir par ALL WITHIN TARGETS)
- Déterminisme : `cargo run --release -p fl-simulation-cli -- replay-check --seed 7`
- Contrats TS : `tools/gen-contracts.sh` après toute modification de `crates/domain`
- Jeu dans le navigateur : `pnpm bridge` puis `pnpm dev` ; desktop : `pnpm --filter @fl/desktop tauri dev`

## Règles impératives
- Aucune règle métier en TypeScript. L'UI envoie des intentions et des **mesures brutes** de QTE.
- Pas d'horloge système ni de RNG global dans `crates/simulation` : utiliser `Rng::stream(seed, usage, contexte)`.
- Toute statistique doit provenir d'un événement simulé.
- Tout texte affiché vient de `game-data/localization/{fr,en}.json` (mêmes clés, mêmes placeholders — testé).
- Données fictives, sauf les **villes** et les **palettes de couleurs** réelles des clubs seniors (décision du 2026-12-10, FOO-10). Restent interdits : noms de clubs, logos, écussons, sponsors, marques, joueurs et entraîneurs réels ; `validate-data` refuse un nom listé dans `excluded_names`. Tout asset ajouté est inscrit dans `docs/assets/LICENSES.md`.
- Ne jamais inventer un résultat de test ou de build ; ne jamais supprimer un test pour faire passer la CI.
- Bug corrigé ⇒ test de non-régression. Règle de simulation modifiée ⇒ nouveau `balance-report` + analyse d'impact dans la PR.
- Conventional Commits, branches par fonctionnalité, pas de push forcé, pas de release publique sans validation.

## Backlog Linear
- Backlog vivant : Linear, équipe `FOO`. Workflow complet (skills `/audit`, `/auto-code`, `/cycle`, labels, statuts, preuves, reprise) : `docs/project/LINEAR_WORKFLOW.md`.
- Un ticket = une branche (`gitBranchName` Linear) = une PR vers `main` contenant `Fixes FOO-n`, le plan et le CR réel des tests.
- Statuts : Todo → In Progress → In Review. Jamais `Done` à la main : c'est le merge qui clôture. Seule `/review-pr` (ou `/cycle`) merge, en squash, une PR approuvée par sa revue (marqueur `verdict=approved` sur le SHA de tête), CI verte, sans `no-auto-merge` ; aucun autre merge par Claude.
- Ne pas démarrer un ticket bloqué par un autre ticket non terminé. Question ou blocage : commentaire signé `🤖 **auto-code**` + label `auto-code:question` / `auto-code:blocked`.
- Pas de ticket sans preuve ni de besoin inventé ; vérifier les tickets existants avant d'en créer.

## Où regarder
- Cahier des charges initial : `docs/product/INITIAL_BRIEF.md` (long : ne le lire que si nécessaire)
- Vision/design : `docs/product/` · architecture/ADR : `docs/architecture/` · backlog/état : `docs/project/`
- Ne charger un document volumineux que si la tâche le nécessite.
