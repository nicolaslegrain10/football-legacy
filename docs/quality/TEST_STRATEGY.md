# Stratégie de tests

| Niveau | Outil | Où | Ce qui est couvert |
|---|---|---|---|
| Unitaires Rust | cargo test | `crates/*/src` | RNG, attributs, calendrier, table, progression, sauvegardes, API |
| Intégration Rust | cargo test | `crates/simulation/tests/engine.rs` | déterminisme, replay, invariants de saison, 3 saisons, effet de l'entraînement, conséquences narratives, chaînes, flux d'intervention, QTE nuancés, phases invalides, entrées invalides |
| Property-based | proptest | idem | 48 matchs aléatoires : tirs cadrés ≤ tirs, buts = événements = lignes individuelles, notes 3-10, minutes ≤ 70, aucun joueur dans les deux équipes |
| Simulation statistique | `balance-report` | CLI | 15 métriques de match + 6 de carrière vs cibles, 0 incohérence buts/événements |
| Déterminisme | `replay-check` | CLI | état identique après rejeu du journal de commandes |
| Unitaires front | Vitest | `packages/qte`, `apps/desktop` | mesures QTE, clavier AZERTY/QWERTY, i18n (parité des clés et des placeholders fr/en), composants |
| Accessibilité | axe-core via Playwright | `apps/desktop/tests/a11y.spec.ts` | WCAG 2.1 A et AA sur tous les écrans principaux, en contraste normal et élevé avec texte agrandi |
| Focus et annonces | Playwright + Vitest | `apps/desktop/tests/focus.spec.ts`, `apps/desktop/src/ui/focus.test.tsx` | WCAG 2.4.3 et 4.1.3 : `document.activeElement` jamais sur `BODY` après chaque transition du parcours principal joué au clavier (événement, semaine, coup d'envoi, intervention, QTE expiré, résultat, résumé) ; piège Tab / Maj+Tab de la boîte d'événement ; région `role="status"` (résumé de semaine, issue d'événement) ; noms accessibles localisés |
| E2E web | Playwright | `apps/desktop/tests` | création → événement → entraînement → match avec QTE réels → résumé → sauvegarde → rechargement → journal ; mode accessibilité |
| Smoke natif | `tools/smoke-native.sh` | Linux (Xvfb) | le binaire Tauri démarre et affiche l'écran titre via IPC |

Les E2E web testent le **vrai moteur Rust** via le pont HTTP, mais pas le runtime Tauri : c'est le rôle du smoke natif (Windows : US-020).

## Règles
- Aucun test supprimé pour faire passer la CI.
- Bug corrigé ⇒ test de non-régression (ex. `ratings_are_clamped`).
- Tout nouvel écran ou nouvelle étape donne le focus à son titre (`tabIndex={-1}`) ou à son action principale (`useFocusOnMount`, `apps/desktop/src/ui/focus.ts`) et s'ajoute à `focus.spec.ts`. Vérification manuelle complémentaire avec Orca ou NVDA.
- Les tests automatisés ne remplacent pas les tests de jeu humains.
- Couverture : `cargo llvm-cov` en CI sur domain, simulation, persistence et game-api. Seuil bloquant de 85 % des lignes ; mesuré à 92,9 % le 2026-12-04.
- Smoke natif Linux en CI (`native-smoke`), avec capture d'écran conservée comme artefact.
