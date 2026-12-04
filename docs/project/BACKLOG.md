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

## Terminé (plan d'évolution, lots 1 à 15)
Voir le détail par lot dans [EVOLUTION_PLAN.md](EVOLUTION_PLAN.md).

| ID | Titre | Lot |
|---|---|---|
| US-012 | Modes de progression temporelle | 2 |
| US-013 | Postes autres qu'attaquant (défense, gardien) | 5 |
| US-014 | Concurrence pour la titularisation | 1 |
| US-015 | Remappage des commandes | 3 |
| US-017 | Détection et centres de formation | 6 |
| US-018 | Export/import de sauvegarde | 3, 9 |
| US-019 | Restauration de la copie de secours | 3 |
| US-020 | Smoke tests natifs en CI | 8 |
| US-021 | Narration enrichie | 4, 13, 16 |
| US-022 | Audio (procédural plutôt que fichiers CC0) | 15 |
| US-023 | Courbes de progression | 7 |
| US-024 | Phaser chargé à la demande | 7 |

## Lot 16 (amélioration continue, 2026-12-04)
| ID | Titre | Prio | Preuve | Statut |
|---|---|---|---|---|
| US-041 | Des événements écrits pour des adolescents se déclenchaient chez les adultes (recruteur « d'un centre de formation » à 25 ans, conseils d'un « joueur des U17 », « le petit nouveau » à 30 ans) | P2 | textes des événements sans limite d'âge ; mesure sur 15 carrières | ✅ limites d'âge, étiquette `youth_only` vérifiée par `validate-data`, test de non-régression |
| US-042 | Répétitivité en seniors : « fatigue » représentait 32 % des événements après 18 ans | P2 | 285 sur 883 événements seniors (15 carrières) | ✅ délai de 3 à 8 semaines ; 17 % pour l'événement le plus fréquent |
| US-043 | Peu d'événements pensés pour les adultes | P2 | 23 événements différents après 18 ans, dont 3 font 69 % | ✅ 5 événements seniors (rumeur de transfert, jeune à encadrer, chant des supporters, voix de l'expérience, match de charité) |
| US-044 | Clubs jeunes conservés dans la sauvegarde après le passage en seniors | P3 | 48 clubs et ~820 joueurs à 19 ans | ✅ retirés dès 19 ans (joueurs connus conservés) |
| US-045 | Part des carrières avec un sponsor avant 20 ans hors cible avec la graine 7 (0,82) | P3 | `balance-report --seed 7` | ✅ seuil de la marque locale 30 → 35 |

## À faire
| ID | Titre | Valeur | Prio | Dépend. | Cplx | Critères d'acceptation |
|---|---|---|---|---|---|---|
| US-016 | Navigation manette dans les menus | Accessibilité | P2 | — | M | Parcours complet d'une semaine à la manette |
| US-030 | Chargement de packs de données depuis le disque | Modding | P3 | — | M | Pack validé, version de données distincte dans les sauvegardes |
| US-046 | Sauvegarde d'environ 1,5 Mo en seniors (800 joueurs) | Disque, vitesse d'autosauvegarde | P3 | — | M | Format compact ou sauvegarde différentielle ; mesure avant/après |
| US-047 | Sélections composées des vrais meilleurs joueurs du monde simulé | Cohérence | P3 | — | M | Les convoqués sont les meilleurs de la nationalité, pas des joueurs générés |
| US-048 | Noms de sélections traduits | i18n | P4 | — | S | Noms des sélections en anglais dans l'interface anglaise |
| US-040 | Reconversion entraîneur / recruteur / agent | Extension | P4 | V1.0 | XL | — |

Anomalies issues de la revue de code : voir [QUALITY_REPORT.md](../quality/QUALITY_REPORT.md).
