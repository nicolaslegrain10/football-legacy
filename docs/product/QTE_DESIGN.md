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
