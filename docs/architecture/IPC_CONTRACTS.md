# Contrats IPC

Source unique : `crates/domain/src/contracts.rs`. Types TypeScript générés par `ts-rs` dans `packages/game-contracts/src/generated/` (`tools/gen-contracts.sh`). La CI échoue si les types générés ne sont pas à jour.

## Requête
`Command` : union étiquetée par `type`.

| type | Paramètres | Phase |
|---|---|---|
| `get_view` | — | toutes |
| `get_catalog` | — | toutes, sans carrière (nationalités, archétypes par poste) |
| `new_career` | `input: NewCareerInput` | — |
| `set_week_plan` | `plan` | Week |
| `resolve_event` | `choice` | Week (événement actif) |
| `advance_week` | — | Week |
| `start_match` | — | PreMatch |
| `match_choose` | `action` | Match |
| `match_submit_qte` | `input: QteInput` | Match |
| `match_continue`, `match_simulate_rest` | — | Match |
| `finish_match` | — | PostMatch |
| `start_next_season` | — | SeasonEnd |
| `update_settings` | `settings` | toutes |
| `list_saves`, `save`, `load`, `delete_save` | `slot`, `label` | toutes (pas de sauvegarde en match) |

## Réponse
`Response { contract_version, view: GameView?, saves?, notice?, export?, hall_of_fame?, catalog? }` (`catalog` : réponse à `get_catalog`, données de référence issues des données de jeu du moteur) ou `ApiError { code, message }`.
Codes : `no_career`, `invalid_input`, `rejected`, `bad_request`, `save_not_found`, `save_corrupted`, `save_incompatible`, `invalid_slot`, `db_error`.

## Transports
- Tauri : commande `command(cmd)` → `Result<Response, ApiError>`.
- Pont HTTP (dev/E2E) : `POST /api/command`, enveloppe `{ ok: true, response } | { ok: false, error }`. Écoute uniquement sur 127.0.0.1.

La vue ne contient jamais le potentiel caché : seulement une estimation floue.
