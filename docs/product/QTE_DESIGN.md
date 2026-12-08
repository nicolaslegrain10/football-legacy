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
| Ballon à 25 m | Frapper (timing), Passe en profondeur (passe), Dribbler (dribble), Conserver (contrôle) |
| Occasion dans la surface | Reprise en une touche (timing), Contrôle puis placer (direction), Remise (auto), Dribbler (dribble) |
| Contre-attaque | Dribbler (dribble), Profondeur (passe), Frapper (timing), Conserver (contrôle) |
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

## Les 7 QTE
Timing, direction, séquence et puissance sont décrits ci-dessous ; dribble, passe et contrôle le sont dans la section suivante.

| Type | Mesure envoyée | Qualité calculée par le moteur |
|---|---|---|
| Timing | erreur signée en ms | 1 − 0,15·e/f dans la fenêtre f, puis décroissance |
| Direction | zone 0-5 + écart au centre 0-1 | (1 − écart)^1,2 ; zone vs plongeon du gardien |
| Séquence | correctes / total / durée | ratio, ×0,6 si hors délai |
| Puissance | puissance 0-1 | écart à la cible vs tolérance |

## Gestes du joueur de champ (FOO-7)
Trois familles gestuelles remplacent la séquence de flèches du dribble et la jauge abstraite de la passe, et donnent un geste à « Conserver ». Le moteur génère un **indice** (`GestureCue`) que l'interface met en scène ; l'interface ne renvoie que des mesures brutes, exprimées en temps moteur (le mode sans contrainte de temps ralentit la scène ×2,5 sans changer la mesure).

| Famille | Action | Ce qu'il faut lire | Mesure envoyée | Lecture du moteur |
|---|---|---|---|---|
| **Dribble** | Dribbler | le défenseur s'engage d'un côté à `commit_ms` | côté choisi (−1/0/1) + temps de réaction (ms, négatif = deviné) | côté opposé : qualité selon la réaction (fenêtre ≈ 350 ms) ; deviné trop tôt : 0,2 à 0,55 ; même côté ou immobile : **échec imposé** (ballon perdu) ; côté du pied faible : ×0,88 |
| **Passe** | Passe en profondeur | course du coéquipier (départ, vitesse), position et rayon de l'intercepteur | point visé sur la course + puissance + instant de lâcher | point visé vs position du coéquipier à l'arrivée du ballon (temps de vol `1100 − 700·puissance` ms) ; dosage vs puissance idéale (trop appuyée : ×0,85) ; balle molle (< 0,7) dans le rayon de l'intercepteur : **interception imposée** ; pied faible : tolérances ×0,8 |
| **Contrôle** | Conserver | hauteur et vitesse du ballon, instant d'arrivée, côté du presseur | erreur de contact (ms) + amorti 0-1 (durée d'appui) + orientation (−1/0/1) | timing du contact ; amorti vs idéal `0,2 + 0,45·vitesse + 0,3·hauteur` ; orienté vers le presseur ×0,55, protéger ×0,85 ; pied faible : tolérances ×0,8 |

Variantes : **zone** (dans la surface, le défenseur attend 250 ms de plus ; l'intercepteur couvre 0,03 de plus, et 0,02 de moins en contre-attaque ou en espace ouvert ; en contre-attaque le ballon du contrôle est plus rapide de 0,1), **pression** (défenseur qui arrive : il s'engage 200 ms plus tôt et presse toujours au contrôle ; la pression élargit le rayon de l'intercepteur jusqu'à 0,06), **coéquipier** (tag « coéquipier qui appelle » ou « ligne haute » : il court plus vite de 0,06), **pied** (pied faible du joueur ou tag « mauvais pied »). Ce que l'interface dessine vient de l'indice, jamais d'une règle recopiée : tolérance effective de la zone de dosage (déjà réduite au pied faible), seuil de passe appuyée, durée de montée de la jauge de passe (`charge_ms`), temps de vol (`flight_fast_ms`, `flight_slow_ms`), durée d'amorti complet (`cushion_full_ms`), côté du pied faible. La scène n'affiche aucun verdict : le résultat vient du moteur. Les zones de danger sont hachurées et les côtés du pied faible sont marqués par un triangle plein, pour ne pas reposer sur la seule couleur. La scène continue de s'animer après le geste (horloge d'affichage distincte de celle des mesures), y compris au ralenti. Les mesures hors bornes (`reaction_ms` ou `error_ms` au-delà de ±600 000 ms) sont refusées. Une passe perdue produit un événement `Interception`. Un QTE gestuel sans indice cohérent se termine en `auto`.

Les indices sont tirés du flux aléatoire du match : même graine et mêmes commandes, même QTE.

La simulation automatique et « laisser mon joueur exécuter » ne passent pas par ces mesures : leur résolution est inchangée, et ils n'émettent pas l'événement `Interception` de la passe interceptée (réservé au geste joué), si bien que les sauvegardes et le rapport d'équilibrage ne bougent pas. Les mesures de dribble et de contrôle au-delà de ±600 000 ms (mode sans contrainte de temps) sont ramenées à la borne, jamais refusées.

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
