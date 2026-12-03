# Plan d'implémentation

## V0.1 (réalisé)
1. Modèle de domaine + contrats + génération TS.
2. RNG déterministe, génération du monde, calendrier.
3. Moteur de match, calibrage par `balance-report`.
4. Interventions, QTE (mesure côté UI, qualité côté moteur).
5. Entraînement et progression ; narration data-driven.
6. Persistance SQLite ; couche `game-api` ; pont HTTP ; shell Tauri.
7. Interface React ; QTE Phaser ; i18n.
8. Tests (unitaires, intégration, proptest, Vitest, Playwright), CI, docs.

## V0.2 (proposé, en attente de validation)
1. US-014 concurrence pour la titularisation (petit, fort impact sur l'intérêt).
2. US-012 modes de progression temporelle.
3. US-013 postes défensifs et gardien.
4. US-017 catégories d'âge et centres de formation (à découper en plusieurs histoires).
5. US-020 smoke tests natifs en CI.
Chaque étape : critères d'acceptation → tests → implémentation → revue indépendante → balance-report → docs → PR.
