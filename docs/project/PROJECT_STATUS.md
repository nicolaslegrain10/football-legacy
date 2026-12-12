# État du projet — V0.1, puis lots 1 à 16 de `main` (2026-12-04)

> **Mise à jour du 2026-12-04 (FOO-14).** `main` contient les lots 1 à 16 (voir [EVOLUTION_PLAN.md](EVOLUTION_PLAN.md)). L'état vérifié — tests, 2 000 carrières complètes sur les 8 postes, performances, écarts — est dans [docs/quality/RECETTE.md](../quality/RECETTE.md). Le test `a11y.spec.ts` (contraste 4,08 sur `.min`) échoue de façon **intermittente** : rouge sur `main` (run 47367378312), vert sur la PR #20, dont l'UI est identique, après relance (run 47427532098) ; il n'est pas corrigé ici. Mise à jour du 2026-12-12 : les PR #14 à #19 (cadence et QTE contextualisés, Android) sont sur `main` et la recette automatisée a été rejouée sur `4cd24187` (E2E, captures, CI GitHub et Android non rejoués) ; voir RECETTE.md §3 et §6. Le reste de ce document décrit la V0.1.

Les évolutions postérieures à la V0.1 sont suivies dans [EVOLUTION_PLAN.md](EVOLUTION_PLAN.md). Ce document décrit la V0.1 ; plusieurs limitations ci-dessous ont été levées depuis (concurrence, avance rapide, tous les postes, centres de formation).

## Ce qui fonctionne réellement
- Création d'une carrière (13 ans, US Bellerive), monde fictif généré de façon déterministe à partir de la seed.
- Semaine : plan d'entraînement (thème, intensité, temps libre), rapport chiffré, états, objectifs du coach.
- 17 événements narratifs (dont 2 chaînes) avec des conséquences immédiates et différées.
- Composition décidée par le coach (titulaire, banc ou hors groupe, avec la raison).
- Matchs simulés, interventions contextuelles et 13 types de QTE jouables (4 génériques : timing, direction, séquence, puissance ; 3 gestes du joueur de champ : dribble, passe, contrôle ; 6 gestes défensifs et de gardien) (clavier, souris, tactile, manette), modes d'accessibilité.
- Résumé du match, classement, calendrier, journal de carrière, bilan de saison et passage à la saison suivante (vieillissement).
- Sauvegardes manuelles et automatiques, copies de secours, contrôle d'intégrité, chargement depuis l'écran titre.
- Français et anglais. Fonctionne entièrement hors ligne.
- Application desktop Tauri : compile sous Linux (et Windows en CI), lancée nativement sous Xvfb (écran titre via IPC).

## Critères d'acceptation V0.1
| Critère | Statut | Preuve |
|---|---|---|
| Lancement local | ✅ | navigateur (pont) + binaire Tauri (smoke Xvfb) |
| Nouvelle carrière | ✅ | E2E |
| Attributs cohérents | ✅ | tests (domaines de validité) |
| Calendrier généré | ✅ | tests calendrier |
| Effectifs | ✅ | 16 joueurs par club |
| Matchs simulés, scores et stats cohérents | ✅ | proptest + balance-report (0 incohérence sur 3 000 matchs) |
| ≥ 3 QTE réellement jouables | ✅ | 4 types ; E2E joue des QTE au clavier |
| Les QTE influencent le match | ✅ | test `qte_outcomes_are_nuanced` |
| Les performances influencent la progression | ✅ | expérience de match, forme, confiance du coach |
| Les choix narratifs ont des conséquences | ✅ | tests narratifs + chaînes |
| Les entraînements ont un effet observable | ✅ | test + rapport hebdomadaire |
| Plusieurs semaines jouables | ✅ | E2E, autopilote sur 3 saisons |
| Sauvegarde / restauration | ✅ | tests persistance + E2E |
| Sans Internet | ✅ | données et polices embarquées |
| Tests critiques passent | ✅ | voir QUALITY_REPORT |
| Aucun bouton fictif sur les écrans principaux | ✅ | revue manuelle des écrans |
| Limitations documentées | ✅ | ci-dessous et BACKLOG |
| Démo reproductible | ✅ | `football-legacy-sim career --seed 7 --seasons 3`, ou seed fixée à la création |
| « Donne envie de jouer un match de plus » | ⏳ | **nécessite un test de jeu humain** |

## Limitations connues
- Seul le poste d'attaquant est équilibré (les autres sont jouables mais ont surtout des situations offensives).
- Le personnage joue presque tous les matchs : la concurrence est trop faible (US-014).
- Une seule ligue de 4 clubs, saisons courtes (11 semaines), pas de centres de formation, de contrats ni de sélections.
- Progression temporelle semaine par semaine uniquement (US-012).
- Pas d'écran de remappage des touches, pas de navigation à la manette dans les menus.
- Export/import de sauvegardes et restauration de secours disponibles dans l'API, pas dans l'UI.
- Pas de son.
- La revue de code indépendante par un agent a été interrompue avant son rapport (voir QUALITY_REPORT).
