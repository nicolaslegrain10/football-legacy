# Recette — 2026-12-12T18:10:04+01:00

- Commit : `4cd2418732ed2af7c1a3507406b842b141707808` (nicolaslegrain10/foo-14-recette-integree)
- Machine : Linux 7.2.8-9-omarchy, 16 cœurs
- Outils : cargo 1.100.1 (3acc79c0c 2026-11-05), node v26.8.1, pnpm 10.28.0

| Étape | Commande | Code | Durée | Journal |
|---|---|---|---|---|
| fmt | `cargo fmt --all -- --check` | 0 | 0 s | [fmt.log](fmt.log) |
| clippy | `cargo clippy --all-targets -- -D warnings` | 0 | 22 s | [clippy.log](clippy.log) |
| cargo-test | `cargo test` | 0 | 103 s | [cargo-test.log](cargo-test.log) |
| front | `pnpm -r typecheck && pnpm -r lint && pnpm -r test` | 0 | 7 s | [front.log](front.log) |
| prettier | `pnpm format:check` | 0 | 2 s | [prettier.log](prettier.log) |
| validate-data | `cargo run -q -p fl-simulation-cli -- validate-data` | 0 | 4 s | [validate-data.log](validate-data.log) |
| replay-check | `cargo run -q --release -p fl-simulation-cli -- replay-check --seed 7` | 0 | 18 s | [replay-check.log](replay-check.log) |
| balance-report | `cargo run -q --release -p fl-simulation-cli -- balance-report` | 0 | 128 s | [balance-report.log](balance-report.log) |
| soak | `cargo run -q --release -p fl-simulation-cli -- soak --careers 2000 --seed 2026` | 0 | 367 s | [soak.log](soak.log) |
| demo-saves | `cargo run -q --release -p fl-simulation-cli -- demo-saves --db "$RECETTE_OUT/demo-saves.sqlite" --seed 7` | 0 | 2 s | [demo-saves.log](demo-saves.log) |
| soak-tests | `cargo test -q --release -p fl-simulation-cli -- --ignored` | 0 | 12 s | [soak-tests.log](soak-tests.log) |
| benchmark | `cargo run -q --release -p fl-simulation-cli -- benchmark --careers 200` | 0 | 1 s | [benchmark.log](benchmark.log) |
| e2e, captures | — | non lancées (SKIP_E2E) | — | — |

Résultat : toutes les étapes ont réussi.
