# Hypothèses et points à arbitrer

## Hypothèses retenues (à confirmer)
1. Une saison de jeu (11 semaines) représente une année de vie ; l'âge augmente à chaque saison.
2. Le personnage commence dans le club le plus modeste de la ligue (pas de choix du club en V0.1).
3. Football à 11, 2 × 35 minutes en U14.
4. Les statistiques cibles sont des hypothèses de design (aucune donnée réelle utilisée).
5. Le joueur ne peut pas sauvegarder pendant un match (il le peut avant et après).
6. L'interface démarre toujours sur l'écran titre, même si une partie est en mémoire.
7. Salaires fictifs en euros bruts mensuels ; premier contrat pro dès 17 ans, au bilan de saison.
8. À 18 ans, un joueur sans contrat passe en seniors : équipe senior de son club formateur, ou meilleur club de National s'il sort d'un centre de formation.
9. Les noms de clubs et de compétitions seniors sont fictifs ; leurs villes et palettes de couleurs sont réelles (saison de référence 2026/27, décision du 2026-12-10). Chaque division compte son effectif réel (18 clubs, 34 journées) et échange 2 clubs avec la division voisine (barrages non modélisés). Détail : `docs/architecture/LEAGUES.md`.

## Décisions qui nécessitent ton arbitrage
| # | Question | Options | Recommandation |
|---|---|---|---|
| A1 | Choisir son club de départ ? | (a) toujours le plus modeste (actuel) · (b) choix parmi les clubs locaux · (c) selon la ville d'origine | (c) : immersion sans casser la promesse « partir d'en bas » |
| A2 | Rythme de la saison junior | 11 semaines (actuel, rapide) · 20-30 semaines (plus réaliste, plus long) | Garder 11 en V0.2, introduire les tournois et sélections pour densifier |
| A3 | Postes jouables en V0.2 | Attaquant + ailier + milieu · tous | Attaquant, ailier, milieu offensif d'abord, puis défense et gardien en V0.3 |
| A4 | Licence du projet | MIT (actuel) · propriétaire · autre | À décider avant toute publication |
| A5 | Distribution | Releases GitHub privées · itch.io · Steam (plus tard) | Releases GitHub privées pendant la beta |
