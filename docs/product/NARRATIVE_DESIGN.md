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

## Anti-répétition
Cooldown par événement, nombre maximal d'occurrences, cooldown de catégorie (2 semaines), au plus un événement par semaine.

## Contenu
35 événements (lot 4) dont 4 chaînes. Historique : V0.1 avec 17 événements dont 2 chaînes (coéquipier en difficulté → remerciement / retour en concurrent ; chambrage d'un rival → face-à-face) et une accroche vers V0.2 (essai en centre de formation). Tous adaptés à des joueurs de 13 à 15 ans : école, famille, amis, vestiaire, coach, presse locale, recruteurs.
