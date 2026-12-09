# ADR-0003 — Déterminisme

**Statut** : Accepté (2026-12)

## Décision
PRNG xoshiro256** maison (pas de dépendance `rand` dont la sortie peut changer). Les sous-flux sont dérivés de (seed, usage, contexte), par exemple (seed, "match", id du match), ce qui rend chaque sous-système indépendant. Aucune horloge système dans la logique. Les mesures QTE sont des entrées explicites. Chaque `GameState` contient `origin` et `command_log`, ce qui permet de rejouer une partie.

### Atomicité des commandes (FOO-17)
Une commande qui modifie l'état est **tout ou rien**. `Engine::apply` exécute le handler sur une copie de l'état ; la copie, avec la commande ajoutée au `command_log`, ne remplace l'état courant que si le handler réussit. En cas d'erreur (ou de panique), l'état et le journal restent inchangés, donc `replay(origin, command_log)` redonne toujours l'état courant. Les commandes en lecture seule (`get_view`) et celles qui remplacent l'état d'un bloc (`new_career`, chargement) ne copient rien. Coût : une copie de l'état (≈ 0,5 ms en fin de carrière) par commande de jeu.

`GameApi::handle` contient toute panique (`catch_unwind`) : elle est journalisée sur stderr avec le type de la commande et renvoyée à l'UI comme erreur `internal`. Comme le moteur n'a jamais publié d'état partiel, il garde le dernier état sain et la commande suivante est servie normalement. Le shell Tauri récupère en plus un verrou empoisonné (`PoisonError::into_inner`).

## Conséquences
Tests : même seed et mêmes commandes donnent un état identique ; rejouer le journal de commandes redonne l'état exact (`replay-check`), y compris après des commandes rejetées ou interrompues (proptest dans `game.rs`, tests de panique dans `crates/game-api/tests/resilience.rs` via la feature de test `fault-injection`). Le déterminisme est garanti pour une version donnée du moteur et des données.
