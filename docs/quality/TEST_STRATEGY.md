# Stratégie de tests

| Niveau | Outil | Où | Ce qui est couvert |
|---|---|---|---|
| Unitaires Rust | cargo test | `crates/*/src` | RNG, attributs, calendrier, table, progression, sauvegardes, API |
| Intégration Rust | cargo test | `crates/simulation/tests/engine.rs` | déterminisme, replay, invariants de saison, 3 saisons, effet de l'entraînement, conséquences narratives, chaînes, flux d'intervention, QTE nuancés, phases invalides, entrées invalides |
| Property-based | proptest | idem | 48 matchs aléatoires : tirs cadrés ≤ tirs, buts = événements = lignes individuelles, notes 3-10, minutes ≤ 70, aucun joueur dans les deux équipes |
| Simulation statistique | `balance-report` | CLI | 68 contrôles (match, carrière, monde) vs cibles, 0 incohérence buts/événements |
| Carrières longues | `soak` | CLI | 2 000 carrières complètes sur les 8 postes : échecs, retraite, résultats et trajectoire par poste, performances |
| Carrières entières et sauvegardes de démo à 34 ans | tests `#[ignore]` de `fl-simulation-cli` | job CI `soak` (release) | reproductibilité entre nombres de threads, retraite des 8 postes, graines 7 et 4 ; les tests du job `rust` ne jouent que des carrières tronquées (~1 s) |
| Recette | `tools/recette.sh` | `target/recette/<date>-<sha>/` | toutes les suites, journaux datés par commit, sauvegardes de démonstration, captures d'écran ([RECETTE.md](RECETTE.md)) |
| Déterminisme | `replay-check` | CLI | état identique après rejeu du journal de commandes |
| Unitaires front | Vitest | `packages/qte`, `apps/desktop` | mesures QTE, clavier AZERTY/QWERTY, i18n (parité des clés et des placeholders fr/en), composants |
| Accessibilité | axe-core via Playwright | `apps/desktop/tests/a11y.spec.ts` | WCAG 2.1 A et AA sur tous les écrans principaux, en contraste normal et élevé avec texte agrandi |
| Focus et annonces | Playwright + Vitest | `apps/desktop/tests/focus.spec.ts`, `apps/desktop/src/ui/focus.test.tsx` | WCAG 2.4.3 et 4.1.3 : `document.activeElement` jamais sur `BODY` après chaque transition du parcours principal joué au clavier (événement, semaine, coup d'envoi, intervention, QTE expiré, résultat, résumé) ; piège Tab / Maj+Tab de la boîte d'événement ; région `role="status"` (résumé de semaine, issue d'événement) ; noms accessibles localisés |
| E2E web | Playwright | `apps/desktop/tests` | création → événement → entraînement → match avec QTE réels → résumé → sauvegarde → rechargement → journal ; mode accessibilité |
| E2E mobile (tactile) | Playwright, projet `mobile` (Pixel 7 émulé : événements tactiles, pointeur grossier) | `apps/desktop/tests/mobile.spec.ts` | parcours complet au doigt (création → événement → onglets → match avec QTE joués au toucher/glisser) ; aucun débordement horizontal et cibles ≥ 48 px en 412×915, 360×640 et 915×412 ; sauvegarde à la mise en arrière-plan (`visibilitychange`) ; QTE figé en arrière-plan ; bouton Retour ; banc `/?qte-lab=<type>` pour chaque type de QTE |
| Smoke natif | `tools/smoke-native.sh` | Linux (Xvfb) | le binaire Tauri démarre et affiche l'écran titre via IPC |

Les E2E web testent le **vrai moteur Rust** via le pont HTTP, mais pas le runtime Tauri : c'est le rôle du smoke natif (Windows : US-020).

Playwright lance toujours son propre pont et son propre Vite (`reuseExistingServer: false`) : un serveur déjà présent sur le port pourrait servir le code d'une autre branche, et Playwright échoue alors avec « is already used ». Les ports se règlent avec `FL_E2E_BRIDGE_PORT` et `FL_E2E_VITE_PORT` (7878 et 5173 par défaut, comme en CI). `tools/e2e.sh` (`pnpm e2e:local`) tire des ports libres, force le `target/` du worktree, garde le journal complet dans `target/e2e-logs/` et n'affiche que le résumé : plusieurs worktrees peuvent lancer leurs E2E en même temps.

Le projet `mobile` émule un téléphone dans Chromium ; ce n'est pas une WebView Android. Le portage Android (FOO-12) est disponible : le job CI `android-smoke` vérifie sur émulateur le bouton Retour réel depuis un sous-écran (relayé à l'application) et `visibilitychange` à l'appui sur Accueil, avec une reprise du même processus (`tools/android-smoke.sh`, lignes `[fl-lifecycle]` lues dans logcat). Restent à vérifier sur émulateur ou appareil : les encoches et le mode bord à bord, ainsi qu'un parcours tactile complet de chaque QTE.

## Règles
- Aucun test supprimé pour faire passer la CI.
- Bug corrigé ⇒ test de non-régression (ex. `ratings_are_clamped`).
- Tout nouvel écran ou nouvelle étape donne le focus à son titre (`tabIndex={-1}`) ou à son action principale (`useFocusOnMount`, `apps/desktop/src/ui/focus.ts`) et s'ajoute à `focus.spec.ts`. Vérification manuelle complémentaire avec Orca ou NVDA.
- Les tests automatisés ne remplacent pas les tests de jeu humains.
- Couverture : `cargo llvm-cov` en CI sur domain, simulation, persistence et game-api. Seuil bloquant de 85 % des lignes ; mesuré à 92,9 % le 2026-12-04.
- Smoke natif Linux en CI (`native-smoke`), avec capture d'écran conservée comme artefact.
