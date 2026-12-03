# Rapport de performance

Machine de mesure : VM Linux, Intel Xeon 2,3 GHz, **2 cœurs**, 7 Go RAM, sans GPU. Build `--release`.

| Mesure | Cible | Mesuré | Méthode |
|---|---|---|---|
| Simulation d'une semaine | < 500 ms | **0,6 ms** | `benchmark --careers 200` |
| Simulation d'une saison complète (11 semaines, 12 matchs) | < 10 s | **6,6 ms** | idem |
| 3 000 matchs | — | < 1 s | `balance-report` |
| Taille d'une sauvegarde (début de saison 1) | — | ~150 ko JSON | `replay-check` |
| Bundle JS | — | 1,7 Mo (477 ko gzip) | `vite build` ; Phaser domine (US-024) |

Non mesuré à ce jour : FPS des QTE, latence IPC Tauri, mémoire de l'application desktop, temps de chargement d'une sauvegarde volumineuse. Ces mesures sont à ajouter avec le monde multi-pays (V0.4), seul point où les budgets risquent d'être contraints.
