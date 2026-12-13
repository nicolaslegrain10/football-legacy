# Rapport de performance

Machine de mesure : VM Linux, Intel Xeon 2,3 GHz, **2 cœurs**, 7 Go RAM, sans GPU. Build `--release`.

| Mesure | Cible | Mesuré | Méthode |
|---|---|---|---|
| Simulation d'une semaine | < 500 ms | **0,6 ms** | `benchmark --careers 200` |
| Simulation d'une saison complète (11 semaines, 12 matchs) | < 10 s | **6,6 ms** | idem |
| 3 000 matchs | — | < 1 s | `balance-report` |
| Taille d'une sauvegarde (début de saison 1) | — | ~150 ko JSON | `replay-check` |
| Bundle JS | — | 1,7 Mo (477 ko gzip) | `vite build` ; Phaser domine (US-024) |

## Mesures du 2026-12-12 (commit `4cd24187`, Linux, 16 cœurs, `--release`)

| Mesure | Mesuré | Méthode |
|---|---|---|
| Saison jeune | 6,0 ms (0,55 ms par semaine) | `benchmark --careers 200` |
| 2 000 carrières complètes · 45 440 saisons | 366,9 s d'horloge, 16 threads (128,7 ms par saison, gonflé par la contention) | [Journal de cette exécution](recette/2026-12-12-4cd24187/soak.log) · `soak --careers 2000 --seed 2026` |
| Sauvegarde JSON à la retraite | médiane 1 651 ko · p95 1 750 ko · max 1 830 ko | idem |

Le 2026-12-04 (commit `01abd8af`, avant #14 à #19) : 5,0 ms par saison jeune, 247,0 s pour 44 977 saisons, sauvegarde médiane 1 628 ko ([journal](recette/2026-12-04-01abd8af/soak.log)). Le 2026-12-12, la machine pouvait être chargée par d'autres compilations : l'écart n'établit pas de régression.

Non mesuré à ce jour : FPS des QTE, latence IPC Tauri, mémoire de l'application desktop, temps de chargement d'une sauvegarde volumineuse. Le monde multi-pays est livré (lot 11) : ces mesures restent à faire, car c'est là que les budgets risquent d'être contraints.
