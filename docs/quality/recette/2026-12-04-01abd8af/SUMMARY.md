# Recette — 2026-12-04T22:10:09+01:00

- Commit : `01abd8afc146e6bec565de94676258126c12cd66` (nicolaslegrain10/foo-14-qa-consolider-la-recette-et-les)
- Machine : Linux 7.2.8-9-omarchy, 16 cœurs
- Outils : cargo 1.100.1 (3acc79c0c 2026-11-05), node v26.8.1, pnpm 10.28.0

| Étape | Commande | Code | Durée | Journal |
|---|---|---|---|---|
| fmt | `cargo fmt --all -- --check` | 0 | 0 s | [fmt.log](fmt.log) |
| clippy | `cargo clippy --all-targets -- -D warnings` | 0 | 2 s | [clippy.log](clippy.log) |
| cargo-test | `cargo test` | 0 | 94 s | [cargo-test.log](cargo-test.log) |
| front | `pnpm -r typecheck && pnpm -r lint && pnpm -r test` | 0 | 5 s | [front.log](front.log) |
| prettier | `pnpm format:check` | 0 | 1 s | [prettier.log](prettier.log) |
| validate-data | `cargo run -q -p fl-simulation-cli -- validate-data` | 0 | 0 s | [validate-data.log](validate-data.log) |
| replay-check | `cargo run -q --release -p fl-simulation-cli -- replay-check --seed 7` | 0 | 0 s | [replay-check.log](replay-check.log) |
| balance-report | `cargo run -q --release -p fl-simulation-cli -- balance-report` | 0 | 96 s | [balance-report.log](balance-report.log) |
| soak | `cargo run -q --release -p fl-simulation-cli -- soak --careers 2000 --seed 2026` | 0 | 248 s | [soak.log](soak.log) |
| demo-saves | `rm -f target/recette/20261204T221009-01abd8af/demo-saves.sqlite* && cargo run -q --release -p fl-simulation-cli -- demo-saves --db target/recette/20261204T221009-01abd8af/demo-saves.sqlite --seed 7` | 0 | 1 s | [demo-saves.log](demo-saves.log) |
| benchmark | `cargo run -q --release -p fl-simulation-cli -- benchmark --careers 200` | 0 | 1 s | [benchmark.log](benchmark.log) |
| e2e | `pnpm e2e` | 1 | 24 s | [e2e.log](e2e.log) |
| captures | `RECETTE_DIR=/home/nicolaslegrain10/dev/football-legacy/target/recette/20261204T221009-01abd8af/captures pnpm --filter @fl/desktop recette:captures` | 0 | 6 s | [captures.log](captures.log) |

Résultat : **au moins une étape a échoué**.
