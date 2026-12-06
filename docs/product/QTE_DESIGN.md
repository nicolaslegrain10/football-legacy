# Interventions et QTE

```mermaid
sequenceDiagram
    participant M as Moteur Rust
    participant UI as React
    participant Q as Phaser (packages/qte)
    M->>UI: Intervention (situation, tags, choix, pertinence?)
    UI->>M: match_choose(action)
    alt action avec QTE
        M->>UI: QteSpec (type, difficulté, fenêtre, durée, séquence…)
        UI->>Q: mountQte(spec)
        Q-->>UI: QteInput (mesure brute : erreur ms, zone+offset, touches, puissance)
        UI->>M: match_submit_qte(input)
    end
    M->>M: qualité = f(mesure, spec) puis résolution
    M->>UI: InterventionResult + suite du match
```

## Situations (6) et choix
| Situation | Choix (QTE) |
|---|---|
| Ballon à 25 m | Frapper (timing), Passe en profondeur (puissance), Dribbler (séquence), Conserver |
| Occasion dans la surface | Reprise en une touche (timing), Contrôle puis placer (direction), Remise (auto), Dribbler (séquence) |
| Contre-attaque | Dribbler, Profondeur, Frapper, Conserver |
| Centre | Tête (timing), Reprise (timing), Laisser filer |
| Penalty | Tirer (direction, gardien qui plonge) |
| Pressing | Presser (timing), Garder sa position |

Les **tags** (défenseur qui arrive, coéquipier qui appelle, gardien avancé, angle fermé, mauvais pied, fatigue, fin de match, score…) modifient la pertinence tactique de chaque choix.

## Situations défensives et de gardien (lot 5)
| Situation | Choix (QTE) |
|---|---|
| Attaquant qui fonce | Tacle debout (séquence), Tacle glissé (timing, risque de faute), Temporiser |
| Passe en profondeur | Couper (timing), Suivre l'attaquant |
| Duel aérien | Dégager de la tête (timing), Marquer l'attaquant |
| Frappe à contrer | Contrer (timing), Fermer l'angle |
| Frappe au but (gardien) | Plonger (direction : lire la zone), Rester au centre |
| Un contre un | Sortir (timing), Plonger (direction) |
| Centre (gardien) | Capter (timing), Boxer (timing) |
| Penalty contre | Plonger (direction) |
| Relance | Rapide (puissance), Longue (puissance), Calmer le jeu |

## Cadence : 10 QTE par match complet (FOO-5)
Module `crates/simulation/src/cadence.rs`, paramètre `intervention.qte_per_90` (10) dans `game-data/balancing/default.json`.

- **Cible** : 10 QTE pour 90 minutes sur le terrain, environ une toutes les 9 minutes. Elle est calculée quand le personnage entre en jeu (coup d'envoi ou remplacement) à partir du temps restant : 2 × 35 min → 8, 2 × 40 min → 9, entrée à la 60e d'un match de 90 min → 3, entrée dans les 4 dernières minutes → 0. Des prolongations (120 min) donneraient 13.
- **Fenêtres** : la cible est découpée en fenêtres égales. Les déclencheurs naturels (dernier tiers, pressing, défense, penalty, tir du personnage) restent aléatoires, mais seulement tant que le quota cumulé est ouvert (pas plus de QTE que de fenêtres commencées). Chaque fenêtre a une échéance (entre 15 % et 50 % de sa durée), tirée sur un flux RNG dédié (`qte-cadence`) : les matchs sans personnage ne changent pas.
- **Opportunité planifiée** : si l'échéance passe sans QTE, la possession suivante crée une situation cohérente avec le poste et la possession. Ballon à l'équipe : relance pour le gardien, centre ou frappe à 25 m pour un défenseur central, contre-attaque ou frappe pour un latéral, tables offensives planifiées (moins d'occasions franches que les déclencheurs naturels) pour les ailiers et attaquants, table des déclencheurs naturels pour les milieux (Cm, Dm). Ballon à l'adversaire : pressing pour les attaquants, tables défensives pour les autres, situations de gardien pour le gardien. Le score agit via les tags (équipe menée ou en tête, fin de match), qui modifient la pertinence des choix.
- **Choix sans QTE** (conserver, temporiser, garder sa position…) : ils ne comptent pas. L'opportunité est replanifiée 3 possessions plus tard (1 en fin de match). En mode automatique, après un refus, le personnage choisit une action avec QTE.
- **Enchaînements** (dribble réussi → occasion, penalty obtenu, relance après un arrêt) : ils peuvent utiliser la fenêtre suivante par avance, pas au-delà. Sans crédit, le penalty est tiré par le meilleur tireur parmi les coéquipiers : le personnage ne tire jamais un penalty sans QTE.
- **Présence** : aucune intervention hors du temps de jeu (banc, sortie, carton rouge). `max_per_match` (24) est un garde-fou sur les seuls QTE ; les choix sans QTE ont un garde-fou distinct, plus large (3 × `max_per_match`). Après une sortie ou un carton rouge, la cible affichée est ramenée au nombre de QTE joués.
- Un vrai tir peut utiliser au plus la fenêtre suivante. Sans crédit, un coéquipier prend le tir ; le joueur ne reçoit pas de tir simulé en son nom. La qualité de l’occasion, déjà tirée par le moteur, sert de base si le joueur tente le tir ; son geste reste déterminant.
- Le QTE planifié attend la deuxième moitié de sa fenêtre pour laisser la priorité aux occasions naturelles. Dans la dernière fenêtre, le QTE planifié peut être proposé plus tôt pour garder le temps d’une nouvelle occasion après un refus.
- Dans le dernier quart d’un match à un but d’écart, le score change la pondération des situations planifiées, pas leur nombre : plus d’occasions directes quand on est mené, et plus de situations pour protéger la surface quand on mène.
- L'écran de match affiche « QTE joués : joués/cible ».

Limites : le moteur n'a ni prolongations ni blessures en cours de match ; la règle « cible proportionnelle au temps restant à l'entrée » les couvrira. Un joueur humain qui refuse systématiquement les actions avec QTE en fin de match peut finir sous la cible : c'est son choix. Le niveau d'implication (faible, normal, élevé) ne change plus la cible, seulement la part de déclencheurs naturels.

## Les 4 QTE
| Type | Mesure envoyée | Qualité calculée par le moteur |
|---|---|---|
| Timing | erreur signée en ms | 1 − 0,15·e/f dans la fenêtre f, puis décroissance |
| Direction | zone 0-5 + écart au centre 0-1 | (1 − écart)^1,2 ; zone vs plongeon du gardien |
| Séquence | correctes / total / durée | ratio, ×0,6 si hors délai |
| Puissance | puissance 0-1 | écart à la cible vs tolérance |

## Résolution
`indice = 0,45·compétence + 0,33·exécution + 0,22·pertinence − défense adverse − fatigue − pression`.
Pour un tir : `P(but) = xG × (0,35 + 1,25·q) × (0,6 + 0,8·compétence) × gardien × pertinence`, plafonnée à 0,85 (0,93 au penalty).
- Un QTE parfait ne garantit pas le but (test : < 90 %).
- Un QTE raté n'est pas forcément catastrophique : faute obtenue, corner, simple perte de balle…
- Des enchaînements naturels : dribble réussi → occasion dans la surface ; pressing réussi → contre-attaque ; dribble fauté dans la surface → penalty.

## Accessibilité
Clavier (Espace/Entrée, flèches, ZQSD, WASD), souris, manette (A + croix), assistance (fenêtres ×1,4), mode sans contrainte de temps, « laisser mon joueur exécuter », résolution automatique de tous les QTE (paramètre), réduction des animations. Les délais dépassés résolvent l'action : aucun blocage possible.

Le remappage des touches existe dans le code (`KeyMap`) ; l'écran de remappage est au backlog (US-015).

## Lisibilité (FOO-30)
Les QTE se lisent sans dépendre de la couleur du club ni de la perception des couleurs (WCAG 1.4.1 et 1.4.11, contraste non textuel ≥ 3:1).

- **Palette partagée** : `packages/qte/src/palette.ts` (`qtePalette(accent, { highContrast })`). Elle est purement visuelle et ne touche à aucune mesure.
- **Curseur** : craie (`#f1efe6`) avec un contour sombre de 2 px. La couleur du club n'apparaît qu'en liseré autour du curseur.
- **Zone cible** : opaque (`#4f8f6a`), encadrée de craie (2 px, 3 px en contraste élevé), avec un cran au début et à la fin et deux repères hors de la barre pour l'instant idéal. La zone se reconnaît à sa forme.
- **Retour à l'appui** : le curseur se fige, un trait marque sa position et un libellé « Tôt », « Tard » ou « Parfait » s'affiche (`qte.feedback.*`). Il est aussi annoncé aux lecteurs d'écran. « Parfait » signifie « dans la zone dessinée ». La mesure brute envoyée au moteur (`error_ms`) est inchangée.
- **Marques du joueur** : `palette.mark` vaut la couleur du club si elle atteint 3:1 sur les deux bandes de pelouse, la craie sinon.
- **Garantie testée** : `palette.test.ts` vérifie les ratios ≥ 3:1 (curseur/zone, curseur/pelouse, zone/pelouse, bordure, marques) pour toutes les couleurs de `game-data` (clubs et sélections), en mode normal et en contraste élevé. `timing-view.test.ts` contient la capture de référence (formes dessinées) du QTE timing.

### Adopter la palette dans une scène QTE
1. Construire la palette une fois : `this.palette = qtePalette(opts.accent, { highContrast: opts.highContrast })`.
2. Remplacer `this.accent` par `palette.mark` pour les marques du joueur (viseur, jauge, joueur contrôlé), et par `cursorShapes(x, y, palette)` pour tout curseur qui traverse une zone.
3. Remplacer les zones `fillStyle(GOOD, 0.35)` par une zone opaque `palette.zoneFill`, encadrée par `palette.zoneBorder` et crantée (`palette.notch`, `palette.notchLength`), comme dans `timingLayout`.
4. Ne jamais porter une information par la seule couleur (`GOOD`/`BAD`) : ajouter une forme, un trait ou un libellé localisé.
5. Ajouter la scène à `palette.test.ts` si elle introduit une nouvelle couleur de fond ou de zone.
