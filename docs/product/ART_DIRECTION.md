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

## Mise en page de l'intervention (FOO-28)
- Ordre : minute, phrase de situation, analyse (pastilles d'indices), « Ton choix » et les boutons de choix, puis l'illustration et la pastille de position **en dessous**.
- À 1280×720, les 4 choix sont visibles sans défilement à 100 % de texte ; à 130 %, au moins le premier choix l'est, sans défilement horizontal (WCAG 1.4.4 et 1.4.10).
- Sous 800 px de hauteur, l'illustration de situation est réduite à 300 px de large.
- L'action principale d'une page (« Lancer la semaine ») est placée dans l'en-tête de page.
- Le rail latéral défile plutôt que de rogner le maillot (club et âge toujours lisibles à 130 %).
- Vérifié par `apps/desktop/tests/layout.spec.ts`, qui joint des captures de référence en 1280×720 et 1920×1080.

## Illustrations animées (lot 8b)
Des scènes originales dans l'esprit des mangas de football, dessinées en SVG par du code :
- lignes de concentration qui scintillent, trame de points, cadre de case encré ;
- silhouettes encrées aux couleurs du club (adversaire aux couleurs du club adverse), avec images rémanentes pour la vitesse, traînées et éclats d'impact ;
- 11 scènes : frappe, dribble, tête, penalty, pressing, tacle, plongeon, relance, célébration, regard, face-à-face.

Usage : écran titre, événements (bandeau « regard »), avant-match (face-à-face), situations de match (selon la situation), résultat d'action (but, arrêt, ballon récupéré…), bilan de saison.
Aucun personnage, logo ni motif emprunté à une œuvre existante. Les animations sont décoratives et non bloquantes, et elles s'arrêtent si les animations sont réduites. Galerie de développement : `pnpm dev`, puis ouvrir `/?gallery`.

## Son, mouvement et accessibilité (lot 15)
- Sons générés par Web Audio : sifflet, clameur du public (bruit filtré), arpèges courts pour les réussites, fanfare des titres. Volume par défaut 60 %, coupure en un clic.
- Mouvement : une seule réaction courte par changement (page, score, action du fil) ; rien ne bloque la lecture ; tout s'arrête avec « Réduire les animations ».
- Lisibilité : texte discret à 4,5:1 minimum ; le texte posé sur la couleur d'un club passe en noir ou blanc si la couleur secondaire n'est pas assez contrastée ; thème à contraste élevé ; texte jusqu'à 130 %.

## Pipeline d'illustrations raster (FOO-11, incrément partiel)
Direction artistique validée ; **aucune image n'est encore livrée** : le jeu affiche le SVG ci-dessus. Les maquettes du dépôt documentaire ne sont pas intégrées sans feu vert distinct.
- **Manifest** : `game-data/art/manifest.json` : 11 scènes, 10 variantes de résultat (`strike`/`penalty`/`header` : `goal`, `miss` ou `saved` ; `dive` : `save`, `beaten` ; `tackle` : `won`, `lost`), 5 calques par scène (`bg`, `fx`, `figure`, `shirt_mask`, `rival_mask`) et provenance de chaque fichier. Un calque `null` n'existe pas encore.
- **Format** : WebP ou PNG 1600×960 (5:3, découpe bannière 8:3), alpha sur `figure` et `fx`, 250 Ko maximum par calque. `bg` et `figure` sont obligatoires ; `fx`, `shirt_mask` et `rival_mask` optionnels.
- **Chargement hors ligne** : fichiers placés dans `apps/desktop/src/assets/art/`, embarqués par Vite ; aucune requête réseau. Si un calque obligatoire manque ou ne se charge pas, `Illustration` affiche le SVG (`data-render="svg"` ; `data-render="art"` pour le raster).
- **Maillots** : `shirt_mask` (gris, blanc = maillot du club) et `rival_mask` (maillot adverse) multiplient la couleur du club, puis celle de l'adversaire, sur `figure` à l'exécution (`tint.ts`). Sans `rival_mask`, les maillots adverses gardent leurs couleurs d'origine.
- **Variantes de résultat** : `variantForOutcome` / `artForResult` (`Illustration.tsx`) associent situation et issue à une variante (but ou raté, arrêt ou battu, tacle gagné ou perdu, penalty marqué ou arrêté) ; la bannière de résultat de `Match.tsx` les utilise. Une variante sans calque reprend les calques de la scène.
- **Parallaxe et particules** : suivent le pointeur et montent doucement ; désactivées par « Réduire les animations » et `prefers-reduced-motion`.
- **Budget mémoire** : 96 Mo d'images décodées au plus pour les scènes **montées** (estimation largeur × hauteur × 4 par calque, plus un canvas de teinte de la taille de `figure`). Une scène complète pèse environ 30,7 Mo ; trois tiennent dans le budget. `ArtBudget` refuse une scène qui dépasserait le budget (le SVG s'affiche à la place) et libère la mémoire au démontage ; la galerie ne monte que les scènes visibles. La galerie `/?gallery` affiche cette estimation, le nombre de scènes refusées et `OVER BUDGET` en cas de dépassement. Ce n'est pas une mesure du processus : à confirmer sur de vrais fichiers.
- **Ajouter un asset** : 1) l'inscrire dans `docs/assets/LICENSES.md`, 2) le placer dans `src/assets/art/`, 3) renseigner le manifest avec sa provenance, 4) `pnpm -r test` valide le tout.
