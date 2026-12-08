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
| Attaquant qui fonce | Tacle debout (tacle), Tacle glissé (tacle, faute si tardif), Temporiser |
| Passe en profondeur | Couper (interception), Suivre l'attaquant |
| Duel aérien | Dégager de la tête (duel aérien), Marquer l'attaquant |
| Frappe à contrer | Contrer (timing), Fermer l'angle |
| Frappe au but (gardien) | Plonger (arrêt), Rester au centre |
| Un contre un | Sortir (sortie), Plonger (arrêt) |
| Centre (gardien) | Capter (timing), Boxer (timing) |
| Penalty contre | Plonger (arrêt, deviner) |
| Relance | Rapide (relance à la main), Longue (relance au pied), Calmer le jeu |

## QTE gestuels défensifs et de gardien (FOO-8)
Le moteur tire un **indice** (`QteSpec.defence`, type `DefenceCue`) avec le RNG du match ; l'UI le met en scène et renvoie des **mesures brutes** en temps moteur (le mode sans contrainte de temps ne fait que ralentir la scène ×2,5). Le moteur (`crates/simulation/src/defensive_qte.rs`) en tire une qualité et, si le geste l'a rendu inévitable, un **verdict imposé** : faute ou échec. Une bonne exécution n'est jamais une réussite garantie : `defending.rs` tire toujours les dés avec la qualité, les compétences et l'adversaire. Fenêtre `f` = `window_ms` (ms), tolérance spatiale `f/1000`.

| Geste | Ce que le joueur lit | Mesure envoyée | Faute imposée | Échec imposé |
|---|---|---|---|---|
| **Tacle** | l'attaquant pousse son ballon d'un côté ; il s'éloigne du pied à `exposed_ms` | erreur signée (ms) + côté du tacle | trop tôt (< −2f) : à travers l'homme ; glissé tardif (> 2f) : par derrière | mauvais côté ; debout tardif (> 3f) ; aucun engagement (≥ 900 ms) |
| **Interception** | la passe part à `pass_ms`, croise la ligne du défenseur à `cross_ms` | position sur la ligne au croisement + instant du premier mouvement | — | parti avant la passe (le passeur change de côté) ; hors de portée (> 2 × allonge) |
| **Duel aérien** | point de chute, attaquant, départ (`start`), ballon à hauteur de tête (ligne verte) exactement à `peak_ms` | position au saut + erreur de saut signée | saut tôt (< −f) collé à l'attaquant | saut tardif (> 3f) ; loin du point de chute |
| **Arrêt** | élan du tireur, puis trajectoire du ballon vers le point visé | point de plongeon (unités de but) + départ du plongeon / frappe | — | plongeon trop tard pour arriver ; parti avant la frappe hors penalty ; trop loin |
| **Sortie** | l'attaquant approche ; touche longue à `touch_ms` ; angle vers les poteaux ; ligne ballon → centre du but | position brute du gardien (`keeper_x`) + erreur de sortie ; le moteur calcule l'angle fermé (`attacker_x × depth`) et l'atteignabilité | sortie tardive (> 3f) : penalty | sortie trop tôt (lob, contournement) ; premier poteau ouvert ; jamais sorti |
| **Relance** | trois partenaires, distance, marquage | cible choisie + puissance | — | partenaire marqué ; ballon trop court |

Qualité : courbes partagées (1 au geste parfait, 0,85 au bord de la tolérance, puis décroissance) sur le temps et la distance ; l'arrêt mesure en mètres réels (but 7,32 × 2,44 m) avec une allonge qui diminue si le plongeon part tard. Les positions impossibles à atteindre (vitesse de l'indice), les mesures non finies et les durées hors de ±600 000 ms sont refusées (`Err`). L'aide « position idéale » de la sortie est décidée par le moteur (`assist` dans l'indice).

Résolution (`defending.rs`) : faute imposée → faute comptée, carton éventuel, penalty si dans la surface (sortie fautive : toujours penalty) ; échec imposé → le duel est perdu ou la relance interceptée, sans tirage ; un gardien battu n'est jamais crédité d'un arrêt. Un tir montré au joueur (indice d'arrêt) est cadré : l'issue est un arrêt ou un but, jamais « à côté » ; seul un tir non montré (sortie battue) peut finir à côté. Sans verdict, la formule existante s'applique ; pour le plongeon, l'arrêt vaut `(0,2 + 0,72·q) × (0,6 + 0,6·compétence)` et la zone de frappe est celle montrée au joueur.

« Laisser mon joueur exécuter » joue l'indice montré : le gardien plonge comme le gardien automatique contre le tir affiché (même zone, même cadrage), avec la qualité d'une exécution automatique. La simulation automatique (`auto_resolve`, sans indice) ne passe pas par ces gestes : le `balance-report` n'est pas modifié.

Fin de l'action : le résultat (`InterventionResult.finish`) renvoie l'indice joué, le verdict, le point d'arrivée du ballon et la position du geste ; l'UI les met en scène (`defence-outcome.ts`) : balle récupérée = ballon aux pieds du défenseur, arrêt = gardien sur le ballon, but = ballon au point visé et gardien battu, faute = coup de sifflet.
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
