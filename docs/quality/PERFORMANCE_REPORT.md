# Rapport de performance

Machine de mesure : VM Linux, Intel Xeon 2,3 GHz, **2 cœurs**, 7 Go RAM, sans GPU. Build `--release`.

| Mesure | Cible | Mesuré | Méthode |
|---|---|---|---|
| Simulation d'une semaine | < 500 ms | **0,6 ms** | `benchmark --careers 200` |
| Simulation d'une saison complète (11 semaines, 12 matchs) | < 10 s | **6,6 ms** | idem |
| 3 000 matchs | — | < 1 s | `balance-report` |
| Taille d'une sauvegarde (début de saison 1) | — | ~150 ko JSON | `replay-check` |
| Bundle JS | — | 1,7 Mo (477 ko gzip) | `vite build` ; Phaser domine (US-024) |

## Mesures du 2026-12-04 (commit `01abd8af`, Linux, 16 cœurs, `--release`)

| Mesure | Mesuré | Méthode |
|---|---|---|
| Saison jeune | 5,0 ms (0,45 ms par semaine) | `benchmark --careers 200` |
| Saison, moyenne sur des carrières complètes (13 ans → retraite) | 87,3 ms de CPU | `soak --careers 2000 --seed 2026` |
| Carrière complète | 1,96 s de CPU ; 2 000 carrières en 247 s sur 16 threads | idem |
| Sauvegarde JSON à la retraite | médiane 1 628 ko · p95 1 747 ko · max 1 828 ko | idem |

Non mesuré à ce jour : FPS des QTE, latence IPC Tauri, mémoire de l'application desktop, temps de chargement d'une sauvegarde volumineuse. Ces mesures sont à ajouter avec le monde multi-pays (V0.4), seul point où les budgets risquent d'être contraints.
