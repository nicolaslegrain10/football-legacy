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
| Ballon à 25 m | Frapper (frappe), Passe en profondeur (puissance), Dribbler (séquence), Conserver |
| Occasion dans la surface | Reprise en une touche (contact), Contrôle puis placer (frappe placée), Remise (auto), Dribbler (séquence) |
| Contre-attaque | Dribbler, Profondeur, Frapper, Conserver |
| Centre | Tête (contact), Reprise (contact), Laisser filer |
| Penalty | Tirer (penalty : le gardien lit une visée figée) |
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
| Type | Mesure envoyée | Qualité calculée par le moteur |
|---|---|---|
| Timing | erreur signée en ms | 1 − 0,15·e/f dans la fenêtre f, puis décroissance |
| Direction | zone 0-5 + écart au centre 0-1 | (1 − écart)^1,2 ; zone vs plongeon du gardien (plongeon du gardien uniquement) |
| Séquence | correctes / total / durée | ratio, ×0,6 si hors délai |
| Puissance | puissance 0-1 | écart à la cible vs tolérance |
| Frappe (FOO-6) | point visé dans le but (x, y en unités de but, hors cadre possible) + puissance 0-1 | dosage vs cible ; l'excès de puissance fait monter le ballon (1,6 hauteur de but par unité) ; hors cadre ⇒ tir non cadré ; placement (distance au centre) ⇒ ×0,8 à ×1,2 |
| Contact (FOO-6) | erreur de contact signée en ms + côté visé 0-1 | timing ; trop tôt ⇒ le ballon s'élève (0,18 hauteur/fenêtre), trop tard ⇒ il fuit vers l'extérieur (0,12 largeur/fenêtre) ; une tête vise bas, une reprise à mi-hauteur |
| Penalty (FOO-6) | point visé + puissance + durée d'immobilité du viseur (ms), mesurée jusqu'au début de la charge | comme la frappe ; si le viseur est resté figé plus de `700 + 900·(1 − gardien)` ms, le gardien plonge du bon côté (désactivé en mode sans contrainte de temps) |

### Gestes contextualisés (FOO-6)
- **Frappe** (Frapper, Contrôle puis placer) : viseur qui dérive dans et autour du but, puis jauge de puissance à maintenir/relâcher. La frappe placée demande moins de puissance (0,42-0,60) et un viseur plus stable ; la frappe de loin plus de puissance (0,64-0,82).
- **Contact** (Reprise, Tête) : le ballon arrive d'un centre ; on choisit le côté (gauche/droite, ou position du pointeur) et on frappe quand il entre dans le cercle de contact.
- **Penalty** : visée libre (nervosité légère), dosage, et duel psychologique : une visée figée trop longtemps est lue par le gardien.
- Le moteur décide tout (cadrage, zone, lecture du gardien, résultat). Le frontend n'envoie que les mesures brutes.
- La simulation automatique et l'exécution automatique gardent la résolution précédente (équilibrage inchangé).
- Limite connue (E2E) : `apps/desktop/tests/gesture-qte.spec.ts` joue la frappe (souris, clavier), le contact (souris, clavier) et vérifie le `kind` envoyé ; le penalty n'y est pas joué car il n'arrive que si le personnage est tireur désigné, ce qu'on ne peut pas provoquer de façon fiable depuis l'UI (couvert par les tests Rust et `gesture.test.ts`). Manette et tactile : non testés sur appareil réel.
- Limite connue : la trajectoire et la réaction du gardien après la résolution ne sont pas encore animées (seul le départ du ballon vers le point visé l'est).

## Résolution
`indice = 0,45·compétence + 0,33·exécution + 0,22·pertinence − défense adverse − fatigue − pression`.
Pour un tir : `P(but) = xG × (0,35 + 1,25·q) × (0,6 + 0,8·compétence) × gardien × pertinence`, plafonnée à 0,85 (0,93 au penalty).
- Un QTE parfait ne garantit pas le but (test : < 90 %).
- Un QTE raté n'est pas forcément catastrophique : faute obtenue, corner, simple perte de balle…
- Des enchaînements naturels : dribble réussi → occasion dans la surface ; pressing réussi → contre-attaque ; dribble fauté dans la surface → penalty.

## Accessibilité
Clavier (Espace/Entrée, flèches, ZQSD, WASD), souris et tactile (le pointeur vise, l'appui maintenu dose, le relâchement frappe), manette (A + croix), assistance (fenêtres ×1,4), mode sans contrainte de temps, « laisser mon joueur exécuter », résolution automatique de tous les QTE (paramètre), réduction des animations. Les délais dépassés résolvent l'action (`deadlineMs` est l'unique source des échéances et des barres de temps) : aucun blocage possible, même une charge maintenue. Un relâchement hors du canvas termine la charge. La réduction des animations ne modifie pas la mesure : la dérive du viseur vient du seul moteur.

Le remappage des touches existe dans le code (`KeyMap`) ; l'écran de remappage est au backlog (US-015).
