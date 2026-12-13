# Narration

Moteur **data-driven** (`crates/simulation/src/narrative.rs`), événements dans `game-data/events/*.json`, textes dans `game-data/localization/{fr,en}.json`. Aucun LLM n'est nécessaire.

## Schéma d'un événement
```json
{
  "id": "struggling_teammate", "version": 1, "category": "dressing_room",
  "priority": 15, "weight": 1.5, "cooldown_weeks": 20, "max_occurrences": 1,
  "follow_up_only": false,
  "conditions": [{ "type": "week_between", "min": 2, "max": 9 }],
  "characters": { "mate": "struggling_teammate" },
  "title_key": "events.struggling_teammate.title", "text_key": "events.struggling_teammate.text",
  "choices": [{
    "id": "help", "text_key": "…", "outcome_key": "…",
    "conditions": [],
    "effects": [{ "type": "relationship", "character": "mate", "affinity": 12, "trust": 10, "memory": "memory.helped" },
                { "type": "set_flag", "flag": "helped_{mate}" }],
    "follow_ups": [{ "event": "struggling_teammate_thanks", "in_weeks": 3 }]
  }],
  "tags": []
}
```
- **Conditions** : âge, semaine, statistique, attribut, drapeau (avec personnages interpolés), relation, dernier match (note, buts, minutes, titulaire, victoire), série sur le banc, poste.
- **Effets** : statistique, attribut, potentiel caché, relation (+ souvenir), drapeaux, journal, bonus d'entraînement, repos forcé.
- **Personnages** : coéquipier, coéquipier en difficulté, plus proche, rival de poste, meilleur coéquipier. Les suites gardent les mêmes personnages.

```mermaid
flowchart LR
    W[Début de semaine] --> D{Suite due ?}
    D -- oui --> A[Activer la suite\n(mêmes personnages)]
    D -- non --> C{Tirage 60 %}
    C -- oui --> F[Filtrer : conditions, cooldown,\noccurrences max, catégorie récente]
    F --> P[Pondération : poids × 4 si priorité max]
    P --> A
```

## Variantes contextuelles (FOO-52)
Un événement qui revient souvent déclare des `variants` : le même événement, avec un titre, un texte et éventuellement des choix adaptés à ce qui vient de se passer.
```json
"variants": [{
  "id": "heavy_defeat", "weight": 3,
  "conditions": [{ "type": "last_match", "metric": "goal_difference", "op": "le", "value": -3 }],
  "title_key": "…(facultatif, sinon le titre de l'événement)",
  "text_key": "events.press_conference.variants.heavy_defeat.text",
  "choices": [ … ]
}]
```
- Au déclenchement, le moteur garde les variantes dont **toutes** les conditions tiennent, tire l'une d'elles selon son `weight` (déterministe, flux `narrative`) et la mémorise dans l'événement actif (`variant`).
- **RG1** : la variante vue la dernière fois pour cet événement (`last_variant`) est écartée tant qu'une autre est éligible ; si elle est la seule éligible, elle sert quand même.
- **Aucune variante éligible** : la version de base s'affiche, sans erreur.
- **RG2** : `choices` n'est utilisé que s'il est déclaré (non vide) ; il remplace alors tous les choix de l'événement. Sinon les choix de base restent.
- **RG3** : un choix qui suppose une victoire (ex. `tease`, « Lui rappeler le score ») porte `last_match { won eq 1 }` ; un test le vérifie.
- Les effets, suites et personnages des choix d'une variante suivent les mêmes règles que ceux de base (`validate-data` les contrôle).
- `text_counts` compte chaque texte affiché (variante comprise) : `balance-report` en tire la part du texte le plus fréquent sur carrières complètes (**RG4**, cible ≤ 5 %).
- Variantes en place : `press_conference` (10), `rival_after_meeting` (5), `fatigue_warning` (5), plus `transfer_rumour` (4) et `veteran_leadership` (3) pour tenir la cible RG4 sur tous les textes. Le « veille de grand match » du ticket n'a pas de condition dans le moteur : remplacé par `after_full_match` et `packed_season`. La série sans but de la conférence de presse s'appuie sur « 0 but en 4 matchs ou plus cette saison ».

## Anti-répétition
Cooldown par événement, nombre maximal d'occurrences, cooldown de catégorie (2 semaines), au plus un événement par semaine, variantes contextuelles sans répétition immédiate (voir ci-dessus).

## Contenu
35 événements (lot 4) dont 4 chaînes. Historique : V0.1 avec 17 événements dont 2 chaînes (coéquipier en difficulté → remerciement / retour en concurrent ; chambrage d'un rival → face-à-face) et une accroche vers V0.2 (essai en centre de formation). Tous adaptés à des joueurs de 13 à 15 ans : école, famille, amis, vestiaire, coach, presse locale, recruteurs.
