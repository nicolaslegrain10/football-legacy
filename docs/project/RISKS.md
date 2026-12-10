# Registre des risques

| Risque | Proba | Impact | Mitigation |
|---|---|---|---|
| Le plaisir de jeu de la boucle n'est pas validé par des humains | Moyenne | Élevé | Session de test de jeu avant V0.2 ; mesurer le temps passé par semaine et par match |
| Personnage presque toujours aligné → peu de tension | Élevée | Moyen | US-014 |
| Répétitivité narrative (17 événements) | Élevée | Moyen | US-021 ; métrique de fréquence dans balance-report |
| Explosion de complexité du monde (V0.4) | Moyenne | Élevé | Niveaux de simulation, budgets de performance mesurés en CI |
| Dérive du déterminisme lors d'évolutions | Faible | Élevé | `replay-check` en CI, PRNG maison figé, sous-flux |
| Rupture de compatibilité des sauvegardes | Moyenne | Moyen | `state_format`, migrations SQLite, refus explicite + secours |
| Builds Windows Tauri non testés localement | Moyenne | Moyen | Job CI `desktop` (windows-latest), US-020 |
| Android non testé sur appareil (parcours carrière, match, sauvegarde, reprise hors ligne ; release sans `INTERNET` à confirmer) | Moyenne | Élevé | Job CI `android-smoke` (lancement hors ligne sur émulateur) ; test manuel documenté dans `docs/architecture/ANDROID.md`, ticket FOO-12 |
| Licences d'assets futurs (sons, illustrations) | Faible | Élevé | Registre `docs/assets/LICENSES.md`, validation avant intégration |
| Bundle front volumineux (Phaser) | Élevée | Faible | US-024 |
