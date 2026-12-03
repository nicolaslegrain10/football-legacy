# Modèle de domaine

```mermaid
classDiagram
    class GameState {
      seed, date, phase
      origin: NewCareerInput
      command_log: Command[]
    }
    class Career {
      archetype, ambition, family_background
      school, family, momentum, scout_interest
      flags, journal, plan, settings
    }
    class Player {
      id, nom, âge, poste(s), pied, numéro
      attributes: Attributes
      potential (caché)
      personality, state: DynamicState
      season: SeasonStats
    }
    class Club { reputation, facilities, squad }
    class Coach { philosophy, formation, quality, youth_trust }
    class Competition { fixtures, weeks_in_season }
    class Fixture { week, home, away, result? }
    class MatchSession { possessions, sides, lines, events, pending? }
    class NarrativeState { active?, scheduled, counts, cooldowns }
    class Relationship { affinity, trust, memories }
    GameState --> Career
    GameState --> "*" Player
    GameState --> "*" Club
    GameState --> Competition
    GameState --> NarrativeState
    GameState --> "0..1" MatchSession
    Club --> Coach
    Club --> "*" Player : squad
    Competition --> "*" Fixture
    Career --> "*" Relationship
    MatchSession --> "*" MatchEvent
    MatchSession --> "0..1" Intervention
```

Le personnage est un `Player` comme les autres (mêmes règles), complété par `Career` (ce qui n'existe que pour lui).
