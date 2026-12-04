# Guide de modding (V0.1)

Les données sont des fichiers JSON dans `game-data/`, validés au chargement. En V0.1, ils sont **intégrés à la compilation** : pour tester une modification, il faut recompiler (`cargo run -p fl-simulation-cli -- validate-data`). Le chargement de packs externes est prévu (US-030).

## Clubs (`clubs/*.json`)
`key`, `name`, `short_name`, `city`, couleurs hexadécimales, `reputation`, `facilities`, `squad_level` (0-100) et `coach` (`philosophy` : possession, counter_attack, pressing, direct, organised, youth_development, results_first ; `formation` : f442, f433, f4231 ; `quality` ; `youth_trust`).

## Compétition (`competitions/*.json`)
`clubs` (clés), `rounds`, `first_match_week`, `rest_weeks_after_round`, `half_length_minutes`, points.

## Événements (`events/*.json`)
Voir le schéma dans [NARRATIVE_DESIGN.md](../product/NARRATIVE_DESIGN.md). Toute clé de texte doit exister dans `localization/fr.json` **et** `en.json`, avec les mêmes `{placeholders}`.

## Équilibrage (`balancing/default.json`)
Paramètres du match, des interventions, de l'entraînement et de la narration. Après modification : `balance-report`.

## Règles
- Contenus fictifs uniquement : pas de vrais clubs, joueurs ou logos.
- Événements adaptés à l'âge du personnage.
- Une modification change la `data_version` : les replays et le déterminisme ne valent que pour une même version de données.
