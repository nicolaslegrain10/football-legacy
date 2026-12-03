# Backlog

Priorités : P0 bloquant · P1 essentiel · P2 important · P3 amélioration · P4 extension future. Complexité : S / M / L / XL.

## Terminé (V0.1)
| ID | Titre | Commits |
|---|---|---|
| US-001 | Créer un personnage (identité, poste, archétype, contexte, seed) | 37af0dc, 9d0876e |
| US-002 | Ligue U14 fictive à 4 clubs, calendrier aller-retour, classement | 37af0dc |
| US-003 | Moteur de match événementiel avec statistiques cohérentes | 37af0dc |
| US-004 | Interventions contextuelles + 4 QTE (timing, direction, séquence, puissance) | 37af0dc, 9d0876e |
| US-005 | Entraînement hebdomadaire et progression non linéaire | 37af0dc |
| US-006 | Moteur narratif data-driven (17 événements, 2 chaînes) | 37af0dc |
| US-007 | Sauvegardes SQLite (manuelles, auto, secours, intégrité) | 37af0dc |
| US-008 | Interface : hub, match, résumé, bilan, profil, club, classement, journal, sauvegardes, paramètres | 9d0876e |
| US-009 | Accessibilité QTE (assistance, sans contrainte de temps, auto) | 37af0dc, 9d0876e |
| US-010 | CLI headless, rapport d'équilibrage, replay | 37af0dc |
| US-011 | CI GitHub Actions (Rust, front, E2E, builds desktop) | 6fc510e |

## À faire
| ID | Titre | Valeur | Prio | Dépend. | Cplx | Critères d'acceptation |
|---|---|---|---|---|---|---|
| US-012 | Modes de progression temporelle (jour, prochain match, prochain événement, saison) | Rythme choisi par le joueur | P1 | — | M | Interruption sur événement majeur ; résultat identique à l'avance semaine par semaine |
| US-013 | Équilibrer les postes autres qu'attaquant (situations défensives, gardien) | Rejouabilité | P1 | — | L | balance-report par poste ; ≥3 situations spécifiques par ligne |
| US-014 | Plus de concurrence pour la titularisation | Tension, « échecs intéressants » | P1 | — | S | Le personnage débute 40-80 % des matchs selon niveau (aujourd'hui ~99 % d'apparitions) |
| US-015 | Écran de remappage des commandes (clavier/manette) | Accessibilité | P2 | — | S | Remappage persistant, testé E2E |
| US-016 | Navigation manette dans les menus | Accessibilité | P2 | — | M | Parcours complet d'une semaine à la manette |
| US-017 | Catégories d'âge U15-U18, détection et centres de formation | V0.2 | P1 | US-013 | XL | Essai → admission ou refus, plusieurs clubs formateurs |
| US-018 | Export/import de sauvegarde dans l'UI | Sécurité des données | P2 | — | S | Fichier JSON exporté puis réimporté identique |
| US-019 | Écran « restaurer la sauvegarde de secours » | Récupération | P2 | — | S | Après corruption simulée, restauration en un clic |
| US-020 | Smoke tests natifs Linux/Windows en CI | Fiabilité release | P1 | — | M | `tools/smoke-native.sh` en CI Linux ; équivalent Windows |
| US-021 | Enrichir la narration (≥ 40 événements, 6 chaînes) | Immersion | P2 | — | L | Aucun événement non-chaîné dans > 60 % des carrières d'une saison |
| US-022 | Audio d'ambiance (sous licence CC0) | Immersion | P3 | — | M | Registre des licences mis à jour |
| US-023 | Courbes de progression dans le profil | Lisibilité du progrès | P2 | — | M | Historique hebdomadaire des attributs affiché |
| US-024 | Découper le bundle JS (Phaser chargé à la demande) | Démarrage | P3 | — | S | Chunk initial < 500 ko |
| US-030 | Chargement de packs de données depuis le disque | Modding | P3 | — | M | Pack validé, version de données distincte dans les sauvegardes |
| US-040 | Reconversion entraîneur / recruteur / agent | Extension | P4 | V1.0 | XL | — |

Anomalies issues de la revue de code : voir [QUALITY_REPORT.md](../quality/QUALITY_REPORT.md).
