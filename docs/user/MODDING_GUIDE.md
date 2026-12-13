# Guide de modding

Les données sont des fichiers JSON dans `game-data/`, validés au chargement. Le jeu livré les **intègre à la compilation**. Un dossier de données se valide sans recompiler :

```sh
cargo run -p fl-simulation-cli -- validate-data --data-dir chemin/vers/mon-pack
```

Le dossier contient un `manifest.json` qui liste les fichiers à charger, par type et dans l'ordre (voir `game-data/manifest.json`). La première compétition est celle de départ. Pour ajouter une compétition ou un fichier de clubs, ajoutez le fichier et inscrivez-le dans le manifeste : aucun changement de code. Les erreurs citent le fichier concerné. Le chargement de packs par le jeu lui-même reste prévu (US-030).

## Pays (`countries/countries.json`)
`code` (3 lettres majuscules, nation définie dans `international/nations.json`) et `name_key` (clé de traduction). Ces pays sont les nationalités proposées à la création de carrière, dans l'ordre du fichier. Chaque code pays de club, de compétition et de réserve de noms doit y figurer.

## Clubs (`clubs/*.json`)
`key`, `name`, `short_name`, `city`, couleurs hexadécimales, `reputation`, `facilities`, `squad_level` (0-100) et `coach` (`philosophy` : possession, counter_attack, pressing, direct, organised, youth_development, results_first ; `formation` : f442, f433, f4231 ; `quality` ; `youth_trust`).

Champs ajoutés : `parent` (clé du club senior d'une équipe jeune), `country` (code pays, `FRA` par défaut).

## Compétition (`competitions/*.json`)
`clubs` (clés), `rounds`, `first_match_week`, `rest_weeks_after_round`, `half_length_minutes`, points, `pro_contracts` (ses clubs proposent des contrats pros), `tier` (niveau dans la pyramide du pays, 0 pour les jeunes), `promoted` et `relegated` (clubs qui montent ou descendent, cohérents entre divisions voisines), `country`.

## Agents (`agents/agents.json`), sponsors (`sponsors/sponsors.json`), sélections (`international/nations.json`)
Agents : réseau, négociation, réputation, commission, stratégie (`prestige`, `playing_time`, `money`). Sponsors : attention médiatique minimale, montant de base, clause (`image` ou `performance`). Sélections : niveaux A et U17, sélectionneur ; tournois à 8 nations (`every`, `offset`). Tout est vérifié par `validate-data`.

## Événements (`events/*.json`)
Voir le schéma dans [NARRATIVE_DESIGN.md](../product/NARRATIVE_DESIGN.md). Toute clé de texte doit exister dans `localization/fr.json` **et** `en.json`, avec les mêmes `{placeholders}`.

**Âge obligatoire** : chaque événement déclare les âges pour lesquels il est écrit, sinon `validate-data` échoue en citant le fichier et l'identifiant (`youth_life.json: event 'x' needs an age_between condition or the any_age tag`).
- `{"type": "age_between", "min": 13, "max": 17}` dans `conditions` pour un événement lié à un âge ;
- ou le tag `any_age` pour un événement valable à tout âge (vestiaire, coach, presse, blessure…).
**Variantes** (`variants`, facultatif) : liste de `{ id, conditions, weight?, title_key?, text_key, choices? }`. Le moteur tire, parmi les variantes dont toutes les conditions tiennent, une variante différente de la dernière vue (si possible) ; sans variante éligible, la version de base s'affiche. `choices`, s'il est déclaré, remplace ceux de l'événement. `validate-data` vérifie les identifiants uniques, les personnages liés et que chaque clé de texte (variantes comprises) existe en `fr` et en `en`. Détail dans `docs/product/NARRATIVE_DESIGN.md`.
- Les événements de formation (centre, U17, recruteurs de centre) s'arrêtent à 18 ans au plus et portent le tag `youth_only` (borne ≤ 21 exigée).
- Les suites (`follow_up_only`) voient leurs conditions réévaluées : donner au moins la borne du parent + 1 an.

## Équilibrage (`balancing/default.json`)
Paramètres du match, des interventions, de l'entraînement et de la narration. Après modification : `balance-report`.

## Règles
- Contenus fictifs uniquement : pas de vrais clubs, joueurs ou logos.
- Événements adaptés à l'âge du personnage (`age_between` ou `any_age`, voir plus haut).
- Une modification change la `data_version` : les replays et le déterminisme ne valent que pour une même version de données.
