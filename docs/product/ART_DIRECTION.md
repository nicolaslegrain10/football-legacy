# Direction artistique

## Concept : « terrain sous les projecteurs »
Un match de jeunes un soir de semaine : gazon tondu en bandes, lignes à la craie, éclairage chaud des projecteurs. La seule couleur forte est **celle du club du joueur**, portée comme un maillot. Elle change si le joueur change de club.

## Tokens (`apps/desktop/src/ui/styles.css`)
| Rôle | Valeur |
|---|---|
| Fond (nuit sur le terrain) | `#0f2620` |
| Surface / surface haute | `#163a30` / `#1d4a3d` |
| Texte craie / atténué | `#f1efe6` / `#b4c3ba` |
| Projecteur (action principale, focus) | `#ffd27a` |
| Victoire / défaite | `#9fe2a8` / `#ff8c7a` |
| Club | variable `--club`, couleur du club |

## Typographie
- **Barlow Condensed** (700/500) : titres, chiffres, score ; elle rappelle les flocages et les tableaux d'affichage.
- **Barlow** (400-600) : texte courant. Corps 16 px, échelle 13 / 15 / 16 / 20 / 26 / 36 / 56 px.
Les polices sont embarquées (paquets `@fontsource`, licence OFL) : rien n'est chargé depuis Internet.

## Élément signature
Le **dos de maillot** en haut de la navigation : nom de famille floqué et grand numéro, aux couleurs du club.

## Règles
- Le texte est aligné à gauche, avec des lignes de moins de 70 caractères.
- Les bordures séparent l'information. Les cartes ne servent pas à décorer.
- Le mouvement est réservé aux QTE et aux retours sur une action du joueur, et peut être réduit.
- Pas de photos, pas de logos réels : écussons générés (deux couleurs), terrain dessiné en CSS ou par Phaser.
- 1920×1080 en référence, utilisable dès 1280×720.
