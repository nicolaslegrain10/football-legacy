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
| **Duel aérien** | point de chute, attaquant, ballon à hauteur de tête à `peak_ms` | position au saut + erreur de saut signée | saut tôt (< −f) collé à l'attaquant | saut tardif (> 3f) ; loin du point de chute |
| **Arrêt** | élan du tireur, puis trajectoire du ballon vers le point visé | point de plongeon (unités de but) + départ du plongeon / frappe | — | plongeon trop tard pour arriver ; parti avant la frappe hors penalty ; trop loin |
| **Sortie** | l'attaquant approche ; touche longue à `touch_ms` ; angle vers les poteaux | écart à la ligne ballon → centre du but + erreur de sortie | sortie tardive (> 3f) : penalty | sortie trop tôt (lob, contournement) ; premier poteau ouvert ; jamais sorti |
| **Relance** | trois partenaires, distance, marquage | cible choisie + puissance | — | partenaire marqué ; ballon trop court |

Qualité : courbes partagées (1 au geste parfait, 0,85 au bord de la tolérance, puis décroissance) sur le temps et la distance ; l'arrêt mesure en mètres réels (but 7,32 × 2,44 m) avec une allonge qui diminue si le plongeon part tard. Les positions impossibles à atteindre (vitesse de l'indice) et les mesures non finies sont refusées.

Résolution (`defending.rs`) : faute imposée → faute comptée, carton éventuel, penalty si dans la surface (sortie fautive : toujours penalty) ; échec imposé → le duel est perdu ou la relance interceptée, sans tirage ; un gardien battu n'est jamais crédité d'un arrêt (le tir est but s'il est cadré, sinon à côté). Sans verdict, la formule existante s'applique ; pour le plongeon, l'arrêt vaut `(0,2 + 0,72·q) × (0,6 + 0,6·compétence)` et la zone de frappe est celle montrée au joueur.

Contrepartie : la simulation automatique (`auto_resolve`) et « laisser mon joueur exécuter » ne passent pas par ces gestes ; le `balance-report` n'est pas modifié.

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
